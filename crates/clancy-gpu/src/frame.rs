//! Frame pacing: the title sets a frame interval and waits for each frame
//! to begin. Ours is a clock started by the first interval set, ticking
//! once per interval; the token is the frame number. Each event kind
//! (origin, vblank, flip) happens once per tick, so two waits for the same
//! kind never end on the same tick: the title polls the origin
//! with "token on time-out" (starting its next frame at once) and is paced
//! by a blocking wait for the flip before each present.
//!
//! shortcut: event offsets are ignored (every event is at the tick); tie
//! the clock to presentation if a title paces by them.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::object::{HRESULT, S_FALSE, S_OK, This};

/// What a wait returns when its time is up first.
const TIMEOUT: HRESULT = S_FALSE;
/// The frame-origin event: the one that starts frames and makes tokens.
const ORIGIN: u32 = 0;
/// Make the frame's token even if the wait times out (the title starts the
/// frame early).
const TOKEN_ON_TIMEOUT: u32 = 2;
const SIXTIETH: Duration = Duration::from_micros(16_667);

struct Clock {
    start: Instant,
    interval: Duration,
    /// The tick number at `start` (ticks go on across interval changes).
    first: u64,
}

static CLOCK: Mutex<Option<Clock>> = Mutex::new(None);
static FRAME: AtomicU64 = AtomicU64::new(0);
/// When the last frame began, for even pacing ([`even_pacing`]).
static LAST_BEGIN: Mutex<Option<Instant>> = Mutex::new(None);
/// When the last swap-chain present occurred, for `CLANCY_OUTPUT_FPS` pacing.
static LAST_PRESENT: Mutex<Option<Instant>> = Mutex::new(None);

fn parse_output_fps(raw: Option<&str>) -> Option<u32> {
    raw.and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|fps| (15..=240).contains(fps))
}

/// Optional final displayed FPS cap (`CLANCY_OUTPUT_FPS`: 15..=240, unset/0 = off).
/// Frame-generation aware: with MVFG 4x active, `CLANCY_OUTPUT_FPS=60` targets
/// 15.0 base FPS (66.67 ms/present) so displayed output locks to 60.0 FPS; with
/// XeSS 2x active, `CLANCY_OUTPUT_FPS=30` targets 15.0 base FPS -> 30.0 FPS.
fn output_fps() -> Option<u32> {
    static FPS: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *FPS.get_or_init(|| {
        let fps = parse_output_fps(std::env::var("CLANCY_OUTPUT_FPS").ok().as_deref());
        if let Some(fps) = fps {
            tracing::info!(
                output_fps = fps,
                "frame pacing: output FPS cap enabled (CLANCY_OUTPUT_FPS={fps}, frame-generation aware)"
            );
        }
        fps
    })
}

fn fg_multiplier_for_cap() -> u32 {
    if crate::xefg::presents() {
        crate::xefg::status().map_or(1, |(_, mult)| mult.max(1))
    } else {
        let active = crate::dlssfg::active_generated_each();
        if active > 0 {
            active + 1
        } else if crate::slfg::live() && crate::dlssfg::asked_count() != 0 {
            crate::dlssfg::asked_count() + 1
        } else {
            1
        }
    }
}

fn compute_output_interval(output_fps: Option<u32>, fg_multiplier: u32) -> Option<Duration> {
    let fps = output_fps?;
    let mult = u64::from(fg_multiplier.max(1));
    let us = (1_000_000u64 * mult + u64::from(fps) / 2) / u64::from(fps);
    Some(Duration::from_micros(us.max(1)))
}

fn output_cap_interval() -> Option<Duration> {
    compute_output_interval(output_fps(), fg_multiplier_for_cap())
}

struct HighResTimer(windows_sys::Win32::Foundation::HANDLE);

impl Drop for HighResTimer {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: handle created by `CreateWaitableTimerExW` in this thread.
            unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
        }
    }
}

thread_local! {
    static HIGH_RES_TIMER: HighResTimer = {
        use windows_sys::Win32::System::Threading::{
            CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateWaitableTimerExW, TIMER_ALL_ACCESS,
        };
        // SAFETY: null security attributes and unnamed timer; returns null on failure.
        let h = unsafe {
            CreateWaitableTimerExW(
                std::ptr::null(),
                std::ptr::null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS,
            )
        };
        HighResTimer(h)
    };
}

/// Sleeps for `dur` with sub-millisecond accuracy via a high-resolution Windows
/// waitable timer plus a short (<0.5 ms) spin tail.
fn sleep_precise(dur: Duration) {
    if dur.is_zero() {
        return;
    }
    let deadline = Instant::now() + dur;
    const SPIN_TAIL: Duration = Duration::from_micros(450);
    if let Some(wait) = dur.checked_sub(SPIN_TAIL)
        && !wait.is_zero()
    {
        let waited = HIGH_RES_TIMER.with(|timer| {
            if timer.0.is_null() {
                return false;
            }
            let ticks = (wait.as_nanos() / 100).clamp(1, i64::MAX as u128) as i64;
            let due = -ticks;
            // SAFETY: valid timer handle and stack `due` pointer; non-periodic, no APC.
            unsafe {
                let ok = windows_sys::Win32::System::Threading::SetWaitableTimer(
                    timer.0,
                    &due,
                    0,
                    None,
                    std::ptr::null(),
                    0,
                );
                if ok == 0 {
                    return false;
                }
                windows_sys::Win32::System::Threading::WaitForSingleObject(
                    timer.0,
                    windows_sys::Win32::System::Threading::INFINITE,
                );
            }
            true
        });
        if !waited {
            std::thread::sleep(wait);
        }
    }
    while Instant::now() < deadline {
        std::hint::spin_loop();
    }
}

/// Enforces `CLANCY_OUTPUT_FPS` right at the swap-chain present boundary so
/// present-to-present cadence stays flat across MVFG 2x-6x, XeSS 2x-4x, FSR,
/// DLSS and native rendering. No-op when `CLANCY_OUTPUT_FPS` is unset.
pub(crate) fn pace_before_present() {
    let Some(target_interval) = output_cap_interval() else {
        return;
    };
    let now = Instant::now();
    let deadline = {
        let last = LAST_PRESENT.lock().unwrap_or_else(|e| e.into_inner());
        last.map(|prev| prev + target_interval)
    };
    if let Some(target) = deadline {
        if let Some(remaining) = target.checked_duration_since(now) {
            sleep_precise(remaining);
        }
        let after = Instant::now();
        let mut last = LAST_PRESENT.lock().unwrap_or_else(|e| e.into_inner());
        *last = Some(if after.saturating_duration_since(target) < Duration::from_millis(2) {
            target
        } else {
            after
        });
    } else {
        *LAST_PRESENT.lock().unwrap_or_else(|e| e.into_inner()) = Some(now);
    }
}

/// Even pacing: frames begin at least one interval apart, never sooner to catch up (see
/// [`wait`]). (Zelbrad/VIda-CLANCY 6426a77.) `CLANCY_EVEN_PACING=1` always, `0` never; unset,
/// while AMD's frame generation generates: measured there (1.7.1, RX 7800 XT, 1440p, the title
/// at 27 fps under a cap of 60) the longest steps between shown pictures 22 % shorter and the
/// slowest 1 % of the title's frames about 60 % faster, no cost in fps; with Intel's
/// frame generation, which paces its own pictures, no gain.
fn even_pacing() -> bool {
    #[derive(Clone, Copy, PartialEq)]
    enum Mode {
        Always,
        Never,
        WithFsr,
    }
    static MODE: std::sync::OnceLock<Mode> = std::sync::OnceLock::new();
    let mode = *MODE.get_or_init(|| match std::env::var("CLANCY_EVEN_PACING").as_deref().map(str::trim) {
        Ok("1") => {
            tracing::info!("frame pacing: even (a frame begins at least one interval after the last, never sooner to catch up)");
            Mode::Always
        }
        Ok("0") => Mode::Never,
        _ => {
            tracing::info!("frame pacing: even while AMD's frame generation generates (CLANCY_EVEN_PACING=1 always, 0 never)");
            Mode::WithFsr
        }
    });
    match mode {
        Mode::Always => true,
        Mode::Never => false,
        Mode::WithFsr => crate::dlssfg::fsr_generating() || output_fps().is_some(),
    }
}

fn clock() -> std::sync::MutexGuard<'static, Option<Clock>> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Device method: a frame every `length` microseconds. The period is how
/// many intervals a frame may take to reach the display (pipeline depth),
/// not part of the rate.
pub(crate) extern "system" fn set_interval(
    _: This,
    _output: This,
    length: u32,
    _period: u32,
    _flags: u32,
) -> HRESULT {
    let interval = match length {
        0 => SIXTIETH,
        us => Duration::from_micros(u64::from(us)),
    };
    REQUESTED_US.store(u64::try_from(interval.as_micros()).unwrap_or(u64::MAX), Ordering::Relaxed);
    let selected = selected_interval(interval);
    tracing::info!(?interval, ?selected, "frame interval: requested and selected");
    start_clock(selected);
    S_OK
}

/// The interval the title last asked for, in microseconds (0: none yet).
static REQUESTED_US: AtomicU64 = AtomicU64::new(0);
/// The frame-rate cap of the title's settings as last applied (the F10
/// menu's or `settings.ini`'s `frame_rate`), 0 before any.
static SETTING_RATE: AtomicU32 = AtomicU32::new(0);

/// A cap other than the title's own 30 or 60 frames a second (40, 120, 240),
/// if one is asked for: `CLANCY_FRAME_RATE` when set (it fixes the setting),
/// else the settings' `frame_rate`.
fn override_rate() -> Option<u32> {
    std::env::var("CLANCY_FRAME_RATE")
        .ok()
        .and_then(|rate| rate.trim().parse::<u32>().ok())
        .or_else(|| Some(SETTING_RATE.load(Ordering::Relaxed)))
        .filter(|rate| (31..=1000).contains(rate))
}

/// The clock's interval for a requested one. The title still requests a
/// 60 Hz device clock with a 40, 120 or 240 setting; requests for longer intervals,
/// such as a 30 Hz sequence, are kept.
fn selected_interval(interval: Duration) -> Duration {
    override_rate()
        .filter(|_| interval <= SIXTIETH)
        .map_or(interval, |rate| Duration::from_secs(1) / rate)
}

/// The clock runs at `interval` from now, after the last tick handed out.
fn start_clock(interval: Duration) {
    let first = LAST.iter().map(|t| t.load(Ordering::Relaxed)).max().unwrap_or(0);
    *clock() = Some(Clock { start: Instant::now(), interval, first });
}

/// The title's settings applied a frame-rate cap of `rate` frames a second
/// (`frame_rate`, field 0x660). The title keeps asking for a 60 Hz device
/// clock whatever its cap, so a cap of 120 or 240 takes effect here: the
/// clock is set again from the interval the title asked for.
pub fn setting_rate(rate: u32) {
    if SETTING_RATE.swap(rate, Ordering::Relaxed) == rate {
        return;
    }
    let requested = REQUESTED_US.load(Ordering::Relaxed);
    if requested == 0 {
        return; // set_interval has not run yet; it reads the rate then.
    }
    let interval = Duration::from_micros(requested);
    let selected = selected_interval(interval);
    if clock_interval() != selected {
        tracing::info!(rate, ?interval, ?selected, "frame interval: the settings' frame-rate cap changed");
        start_clock(selected);
    }
}

/// The clock's interval now (a sixtieth before the title set one).
fn clock_interval() -> Duration {
    clock().as_ref().map_or(SIXTIETH, |c| c.interval)
}

/// Device method: events are scheduled at every tick.
pub(crate) extern "system" fn schedule(
    _: This,
    _kind: u32,
    _offset: u32,
    _list: *const u8,
    _flags: u32,
) -> HRESULT {
    S_OK
}

/// Frames begun so far (frame waits that ended).
pub fn current() -> u64 {
    FRAME.load(Ordering::Relaxed)
}

/// Per event kind (origin, vblank, flip and later kinds): the last tick a
/// wait for it ended on.
static LAST: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn last(kind: u32) -> &'static AtomicU64 {
    &LAST[(kind as usize).min(LAST.len() - 1)]
}

/// The next tick after now and after the last one a wait for `kind` ended
/// on (an event happens once per tick: a wait woken a little early must not
/// let the next one end on the same tick), and how long until it.
fn next_tick(kind: u32) -> (u64, Duration, Duration) {
    let mut clock = clock();
    let c = clock.get_or_insert_with(|| Clock {
        start: Instant::now(),
        interval: SIXTIETH,
        first: 0,
    });
    let elapsed = c.start.elapsed().as_nanos();
    let interval = c.interval;
    let interval_ns = interval.as_nanos().max(1);
    let tick =
        (c.first + (elapsed / interval_ns + 1) as u64).max(last(kind).load(Ordering::Relaxed) + 1);
    let at = u128::from(tick - c.first) * interval_ns;
    (
        tick,
        Duration::from_nanos(at.saturating_sub(elapsed) as u64),
        interval,
    )
}
/// Device method: blocks until the next tick (or the time-out); an origin
/// wait then hands out the new frame's token. Other events keep the token
/// the title passes. Ticks are absolute (start plus whole intervals), so
/// lateness never accumulates.
pub(crate) extern "system" fn wait(
    _: This,
    kind: u32,
    timeout_ms: u32,
    _list: *const u8,
    flags: u32,
    token: *mut u64,
) -> HRESULT {
    clancy_tracy::title_thread_name("title: waits for frame events");
    let _zones = crate::submitzones::enter(crate::submitzones::Place::FrameWait);
    let origin = kind == ORIGIN;
    let (mut tick, mut wait, interval) = next_tick(kind);
    let limit = Duration::from_millis(u64::from(timeout_ms));
    // A poll: its time is up before the clock's next tick can come.
    let _timed = crate::framewaits::call(if limit < interval {
        crate::framewaits::Call::EventPoll
    } else {
        crate::framewaits::Call::EventWait
    });
    // A blocking wait for an event that has happened since the last wait
    // for it ended (a frame took longer than a tick) ends at once, on the
    // tick that passed: sleeping on to the next one cost 17 ms of every
    // 730 ms frame (one run: "2.0 frame waits sleeping 16.8 ms"). Polls (a
    // time-out shorter than a tick) answer as before.
    let target_interval = output_cap_interval().map_or(clock_interval(), |cap| cap.max(clock_interval()));
    let even = origin && even_pacing() && limit >= interval;
    if even {
        // Even pacing (`CLANCY_EVEN_PACING=1` or `CLANCY_OUTPUT_FPS`): a frame begins one interval
        // after the last one began, or at once if it is late, but never sooner.
        let begun = *LAST_BEGIN.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        wait = begun.map_or(Duration::ZERO, |b| (b + target_interval).saturating_duration_since(now));
    } else if limit >= wait
        && tick > last(kind).load(Ordering::Relaxed) + 1
    {
        tick -= 1;
        wait = Duration::ZERO;
    }
    crate::framewaits::slept(wait.min(limit).as_micros() as u64);
    let hr = if wait > limit {
        std::thread::sleep(limit);
        TIMEOUT
    } else {
        if even && output_fps().is_some() {
            sleep_precise(wait);
        } else {
            std::thread::sleep(wait);
        }
        last(kind).fetch_max(tick, Ordering::Relaxed);
        if even {
            // The begin kept on the even schedule when on time (the sleep's few hundred
            // microseconds over do not add up), moved to now when late.
            let now = Instant::now();
            let mut begun = LAST_BEGIN.lock().unwrap_or_else(|e| e.into_inner());
            let target = begun.map_or(now, |b| b + target_interval);
            *begun = Some(if now.saturating_duration_since(target) < Duration::from_millis(2) { target } else { now });
        }
        S_OK
    };
    #[cfg(feature = "diagnostics")]
    {
        use crate::copystat::{C, add};
        add(C::PaceWaits, 1);
        add(C::PaceUs, wait.min(limit).as_micros() as u64);
    }
    // A frame begun on a time-out takes no tick: its flip still does.
    if origin && (hr == S_OK || flags & TOKEN_ON_TIMEOUT != 0) {
        // Tokens count frames (consecutive), not ticks.
        let frame = FRAME.fetch_add(1, Ordering::Relaxed) + 1;
        // The title's frame as it begins one: the origin event's new token.
        clancy_tracy::frame_mark_named!("title frame (origin event)");
        crate::host::tick();
        crate::cardmem::pressure_tick(frame);
        crate::stall::start();
        crate::reflex::submit_begin();
        if !token.is_null() {
            // SAFETY: checked non-null; the title passes its token.
            unsafe { token.write(frame) };
        }
    }
    #[cfg(feature = "diagnostics")]
    tracing::trace!(
        kind,
        timeout_ms,
        flags,
        hr,
        tick,
        wait_us = wait.as_micros() as u64,
        frame = current(),
        "frame wait: returned"
    );
    hr
}

/// Device method: no statistics are kept, so none are returned.
pub(crate) extern "system" fn statistics(
    _: This,
    _token: u64,
    _kinds: u32,
    count: *mut u32,
    _out: *mut u8,
) -> HRESULT {
    if !count.is_null() {
        // SAFETY: checked non-null.
        unsafe { count.write(0) };
    }
    S_OK
}

#[cfg(test)]
mod output_fps_tests {
    use super::{Duration, compute_output_interval, parse_output_fps};

    #[test]
    fn parses_valid_output_fps_bounds() {
        assert_eq!(parse_output_fps(None), None);
        assert_eq!(parse_output_fps(Some("0")), None);
        assert_eq!(parse_output_fps(Some("14")), None);
        assert_eq!(parse_output_fps(Some("15")), Some(15));
        assert_eq!(parse_output_fps(Some(" 60 ")), Some(60));
        assert_eq!(parse_output_fps(Some("240")), Some(240));
        assert_eq!(parse_output_fps(Some("241")), None);
    }

    #[test]
    fn scales_base_interval_by_fg_multiplier() {
        assert_eq!(compute_output_interval(None, 4), None);
        // 30 FPS output with 2x FG -> 15 FPS base (66.667 ms)
        assert_eq!(compute_output_interval(Some(30), 2), Some(Duration::from_micros(66_667)));
        // 60 FPS output with MVFG 4x -> 15 FPS base (66.667 ms)
        assert_eq!(compute_output_interval(Some(60), 4), Some(Duration::from_micros(66_667)));
        // 80 FPS output with MVFG 4x -> 20 FPS base (50.000 ms)
        assert_eq!(compute_output_interval(Some(80), 4), Some(Duration::from_micros(50_000)));
        // Native (1x) 60 FPS -> 16.667 ms
        assert_eq!(compute_output_interval(Some(60), 1), Some(Duration::from_micros(16_667)));
    }
}
