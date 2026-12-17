//! Pause-menu "Quit to Desktop" option: shown cleanly at the bottom-left of
//! GTA VI's native Pause Menu dark sidebar whenever the pause menu is open
//! (and hidden on gameplay, world map, loading screens, and F10 menu).
//!
//! Uses a two-step confirmation so the player can never quit accidentally:
//! - Keyboard: press `End` once to arm ("Confirm quit?"), press `End` again to
//!   cleanly suspend the title and exit to the desktop (`Esc` / `Ctrl` cancels).
//! - Gamepad: press `LB + RB` together once to arm, again to quit (`B` cancels).
//! - Mouse: left-clicking the row when the cursor is visible arms / confirms.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;

/// Virtual key for triggering Quit to Desktop from the pause menu (`VK_END`).
pub(crate) const VK_QUIT: u8 = 0x23;
const VK_ESC: u8 = 0x1B;
const VK_CTRL: u8 = 0x11;
const VK_LCTRL: u8 = 0xA2;
const VK_RCTRL: u8 = 0xA3;

/// Armed confirmation times out back to idle after this duration.
const ARM_TIMEOUT: Duration = Duration::from_secs(6);

/// Whether the pause-menu quit row is currently visible (for mouse hit-testing).
static VISIBLE: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct State {
    shown: bool,
    armed_at: Option<Instant>,
    pad_mode: bool,
    /// Last rendered snapshot key so we only repaint on visual changes.
    drawn: Option<(bool, bool, &'static str)>,
    /// Edge-detection latches.
    prev_trigger: bool,
    prev_cancel: bool,
    /// Swallow cancel keys/buttons until released after canceling confirmation.
    swallow_cancel: bool,
    /// Pending mouse click recorded on the window thread.
    pending_click: bool,
}

static STATE: Mutex<State> = Mutex::new(State {
    shown: false,
    armed_at: None,
    pad_mode: false,
    drawn: None,
    prev_trigger: false,
    prev_cancel: false,
    swallow_cancel: false,
    pending_click: false,
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    /// Overlay hidden (not in pause menu).
    Hidden,
    /// Overlay visible; `armed` indicates confirmation prompt active.
    Visible { armed: bool, swallow_cancel: bool },
    /// Confirmed quit: caller triggers clean shutdown.
    Quit,
}

impl State {
    fn step(
        &mut self,
        pause_open: bool,
        trigger_down: bool,
        cancel_down: bool,
        pad_mode: bool,
        now: Instant,
    ) -> Outcome {
        let clicked = std::mem::take(&mut self.pending_click);
        if !pause_open {
            self.shown = false;
            self.armed_at = None;
            self.prev_trigger = trigger_down;
            self.prev_cancel = cancel_down;
            self.swallow_cancel = false;
            return Outcome::Hidden;
        }

        self.shown = true;
        self.pad_mode = pad_mode;

        if let Some(at) = self.armed_at
            && now.saturating_duration_since(at) >= ARM_TIMEOUT
        {
            self.armed_at = None;
        }

        let trigger_edge = (trigger_down && !self.prev_trigger) || clicked;
        let cancel_edge = cancel_down && !self.prev_cancel;
        self.prev_trigger = trigger_down;
        self.prev_cancel = cancel_down;

        if !cancel_down {
            self.swallow_cancel = false;
        }

        if self.armed_at.is_some() {
            if cancel_edge {
                self.armed_at = None;
                self.swallow_cancel = cancel_down;
                return Outcome::Visible {
                    armed: false,
                    swallow_cancel: self.swallow_cancel,
                };
            }
            if trigger_edge {
                self.armed_at = None;
                self.shown = false;
                return Outcome::Quit;
            }
        } else if trigger_edge {
            self.armed_at = Some(now);
        }

        Outcome::Visible {
            armed: self.armed_at.is_some(),
            swallow_cancel: self.swallow_cancel,
        }
    }
}

/// Records a left-click on the title window if the pause-menu quit row is
/// visible and the click landed inside it. Returns `true` when consumed.
pub(crate) fn try_click(hwnd: HWND, lparam: LPARAM) -> bool {
    if !VISIBLE.load(Ordering::Acquire) {
        return false;
    }
    let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: `hwnd` is the live title window and `rect` is stack-allocated.
    if unsafe { GetClientRect(hwnd, &mut rect) } == 0 {
        return false;
    }
    let w = (rect.right - rect.left) as f32;
    let h = (rect.bottom - rect.top) as f32;
    if w <= 1.0 || h <= 1.0 {
        return false;
    }
    let x = ((lparam & 0xFFFF) as i16) as f32;
    let y = (((lparam >> 16) & 0xFFFF) as i16) as f32;
    let (nx, ny) = (x / w, y / h);
    if !clancy_gpu::overlay::pausebar::pause_quit_hit(nx, ny, w / h) {
        return false;
    }
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if !s.shown {
        return false;
    }
    s.pending_click = true;
    true
}

/// Result of one input poll while checking the pause-menu quit row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PollResult {
    /// Strip `VK_END` from keys passed to the title (pause menu is open).
    pub strip_quit_key: bool,
    /// Strip `LB + RB` from pad buttons passed to the title while triggering.
    pub strip_pad_chord: bool,
    /// Strip `Esc` / `Ctrl` / `B` while canceling an armed quit prompt so the
    /// pause menu itself stays open.
    pub swallow_cancel: bool,
}

/// Polled from `gameinput` on every host input cycle. Updates the pause-menu
/// quit overlay and cleanly ends the title when confirmed.
pub(crate) fn poll(
    trigger_key_down: bool,
    trigger_pad_chord: bool,
    cancel_key_down: bool,
    cancel_pad_down: bool,
    pad_mode: bool,
) -> PollResult {
    let pause_open = crate::mousehook::is_pause_menu_active()
        && !crate::settings::is_open()
        && !crate::mapmouse::is_map_active()
        && !crate::modules::lifecycle::title_ending();

    let trigger_down = trigger_key_down || trigger_pad_chord;
    let cancel_down = cancel_key_down || cancel_pad_down;
    let now = Instant::now();

    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let outcome = s.step(pause_open, trigger_down, cancel_down, pad_mode, now);

    match outcome {
        Outcome::Hidden => {
            VISIBLE.store(false, Ordering::Release);
            if s.drawn.take().is_some() {
                clancy_gpu::overlay::pausebar::hide();
            }
            PollResult::default()
        }
        Outcome::Visible { armed, swallow_cancel } => {
            VISIBLE.store(true, Ordering::Release);
            let label = clancy_core::i18n::text("pause.quit.label");
            let key = (armed, pad_mode, label);
            if s.drawn != Some(key) {
                s.drawn = Some(key);
                let confirm = clancy_core::i18n::text("pause.quit.confirm");
                let cancel_word = clancy_core::i18n::text("pause.quit.cancel");
                let key_hint = if pad_mode { "LB+RB" } else { "End" };
                let cancel_hint = if pad_mode {
                    format!("B {cancel_word}")
                } else {
                    format!("Esc {cancel_word}")
                };
                clancy_gpu::overlay::pausebar::show(
                    armed,
                    label.to_owned(),
                    confirm.to_owned(),
                    key_hint.to_owned(),
                    cancel_hint,
                );
            }
            PollResult {
                strip_quit_key: true,
                strip_pad_chord: trigger_pad_chord,
                swallow_cancel,
            }
        }
        Outcome::Quit => {
            VISIBLE.store(false, Ordering::Release);
            s.drawn = None;
            drop(s);
            clancy_gpu::overlay::pausebar::hide();
            crate::modules::lifecycle::end_title("pause menu quit to desktop", Box::new(|| {}));
            PollResult {
                strip_quit_key: true,
                strip_pad_chord: true,
                swallow_cancel: true,
            }
        }
    }
}

/// Returns `true` if `vk` is a keyboard cancel key for the armed quit prompt.
pub(crate) fn is_cancel_vk(vk: u8) -> bool {
    matches!(vk, VK_ESC | VK_CTRL | VK_LCTRL | VK_RCTRL)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_step_confirm_cancel_timeout_and_pause_close() {
        let mut s = State::default();
        let t0 = Instant::now();

        // Not paused -> hidden.
        assert_eq!(s.step(false, false, false, false, t0), Outcome::Hidden);

        // Open pause menu -> visible, idle.
        assert_eq!(
            s.step(true, false, false, false, t0),
            Outcome::Visible { armed: false, swallow_cancel: false }
        );

        // First trigger press -> armed (holding it does not immediately quit).
        assert_eq!(
            s.step(true, true, false, false, t0 + Duration::from_millis(20)),
            Outcome::Visible { armed: true, swallow_cancel: false }
        );
        assert_eq!(
            s.step(true, true, false, false, t0 + Duration::from_millis(40)),
            Outcome::Visible { armed: true, swallow_cancel: false }
        );

        // Release trigger -> stays armed.
        assert_eq!(
            s.step(true, false, false, false, t0 + Duration::from_millis(80)),
            Outcome::Visible { armed: true, swallow_cancel: false }
        );

        // Cancel press -> disarms and swallows cancel while held.
        assert_eq!(
            s.step(true, false, true, false, t0 + Duration::from_millis(120)),
            Outcome::Visible { armed: false, swallow_cancel: true }
        );
        assert_eq!(
            s.step(true, false, false, false, t0 + Duration::from_millis(160)),
            Outcome::Visible { armed: false, swallow_cancel: false }
        );

        // Re-arm and let timeout expire -> returns to idle.
        let t1 = t0 + Duration::from_secs(1);
        assert_eq!(
            s.step(true, true, false, false, t1),
            Outcome::Visible { armed: true, swallow_cancel: false }
        );
        assert_eq!(
            s.step(true, false, false, false, t1 + ARM_TIMEOUT + Duration::from_millis(10)),
            Outcome::Visible { armed: false, swallow_cancel: false }
        );

        // Re-arm via mouse click, then confirm via second click -> Quit.
        let t2 = t1 + Duration::from_secs(8);
        s.pending_click = true;
        assert_eq!(
            s.step(true, false, false, false, t2),
            Outcome::Visible { armed: true, swallow_cancel: false }
        );
        s.pending_click = true;
        assert_eq!(
            s.step(true, false, false, false, t2 + Duration::from_millis(100)),
            Outcome::Quit
        );

        // Closing pause menu clears armed state cleanly.
        assert_eq!(
            s.step(true, true, false, true, t2 + Duration::from_secs(1)),
            Outcome::Visible { armed: true, swallow_cancel: false }
        );
        assert_eq!(
            s.step(false, false, false, true, t2 + Duration::from_secs(2)),
            Outcome::Hidden
        );
        assert_eq!(
            s.step(true, false, false, true, t2 + Duration::from_secs(3)),
            Outcome::Visible { armed: false, swallow_cancel: false }
        );
    }
}
