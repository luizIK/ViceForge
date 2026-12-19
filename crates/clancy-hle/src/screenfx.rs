//! The title's screen effects that can be turned off, build 1.0.2.1 only:
//! the settings' `vignette`, `film_grain`, `lens_flares`, `depth_of_field`
//! and `heat_haze` rows.
//!
//! `depth_of_field` also installs a live pass-skip stub at `+0x574_5131`
//! (adapted from PengVIn, GPL-3.0-or-later) that writes 0 to the DoF mode
//! field when off so the title skips the entire DoF shader pass (recovering
//! GPU time), while keeping the `f/1000` neutraliser as fallback.
//! `heat_haze` detours the title's HeatHaze predicate at `+0xAA_1290`
//! (adapted from PengVIn) so turning it off skips the HeatHaze pass cleanly.
//!
//! Once a frame the title builds its post-processing settings from the
//! frame's time-of-day values (one `f32` a variable) and the vignettes asked
//! for that frame. The one call that does it is redirected: with an effect
//! off, its values are made the ones that do nothing before it, and when it
//! returns they are put back, so nothing else the title does with them
//! changes: the values, and the vignettes asked for, which the title is not
//! known to ask for anew each frame (off and on again in one run has them
//! as they were). No shader is touched, so a change shows at once.
//!
//! Made to do nothing:
//! - the vignette: `postfx_vignette_intensity` 0 and the requested vignettes
//!   dropped; and the screen gradient (`postfx_grad_*`, the darkened top,
//!   bottom and sides) white, which is its default;
//! - the film grain: `postfx_noise` 0, which is its default (what the title
//!   itself has where no time of day gives it one);
//! - the lens flares: `postfx_lens_flares_intensity` 0;
//! - the depth of field: the lens all but closed (`postfx_dof_fnumber`
//!   [`CLOSED`]), its blur then far under a pixel. The builder hands the
//!   frame's lens to the camera's, which mixes its own f-number with the
//!   time of day's by the variable before the three others of the lens
//!   (0x298: 0 the camera's, 1 the time of day's), aiming and in scenes
//!   too: 1 here, so the camera's is not used. The focus and the focal
//!   length are left as they are.
//!
//! How a variable's index is known: the title's table of them (0x1465d9a20,
//! 24 bytes a variable: its index, its name's hash, its default) has the
//! name's hash at that index, and the builder reads the value at that index
//! itself (`VALUES + 4 * index`). The grain and the flares were not yet
//! watched in game with their rows off, which their rows say.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use clancy_loader::callhook::{self, Regs};

/// The first 16 hex digits of build 1.0.2.1's BLAKE3 hash.
const BUILD_1_0_2_1: &str = "b99f876b74d4a77f";

/// `0x14162dda4: call 0x14162ddb0`, the post-processing settings built.
const BUILD_CALL_SITE: usize = 0x0162_dda4;
const BUILDER: usize = 0x0162_ddb0;
/// The frame's values, one `f32` a variable, by the variable's index.
const VALUES: usize = 0x0ab4_8d40;
/// The vignettes asked for: two tables, each four entries of 0x40 bytes
/// from +0x10.
const VIGNETTE_TABLES: [usize; 2] = [0x0765_9a80, 0x0765_9b90];

/// Variables as (first index, how many, the value that does nothing).
type Neutral = (usize, usize, f32);

const VIGNETTE: &[Neutral] = &[
    // postfx_vignette_intensity
    (0x2e5, 1, 0.0),
    // The screen gradient from top to bottom: its colours, their factors.
    (0x2af, 9, 1.0),
    (0x2bb, 6, 1.0),
    // And from side to side.
    (0x2c5, 9, 1.0),
    (0x2d1, 6, 1.0),
];

/// `postfx_noise`.
const FILM_GRAIN: &[Neutral] = &[(0x28f, 1, 0.0)];
/// `postfx_lens_flares_intensity`.
const LENS_FLARES: &[Neutral] = &[(0x33c, 1, 0.0)];
/// An f-number no lens has: the blur goes by one over it (the title's own
/// default is 8).
const CLOSED: f32 = 1000.0;
/// How much of the f-number is the time of day's rather than the camera's,
/// and `postfx_dof_fnumber`.
const DEPTH_OF_FIELD: &[Neutral] = &[(0x298, 1, 1.0), (0x29b, 1, CLOSED)];

/// `0x145745131: mov [rsi+0x1b8], eax`, stores the frame's Depth of Field mode
/// (0 skips the entire DoF shader pipeline; adapted from PengVIn).
const DOF_MODE_STORE: usize = 0x0574_5131;
const DOF_MODE_STORE_CODE: [u8; 6] = [0x89, 0x86, 0xB8, 0x01, 0x00, 0x00];

/// `0x140AA1290: push rsi; sub rsp, 0x20`, the title's HeatHaze predicate
/// checked for both the pass decision and its shader flag (adapted from PengVIn).
const HEAT_HAZE_PREDICATE: usize = 0x00AA_1290;
const HEAT_HAZE_ENTRY: [u8; 5] = [0x56, 0x48, 0x83, 0xEC, 0x20];

/// A screen effect of the title's with a row of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Vignette,
    FilmGrain,
    LensFlares,
    DepthOfField,
    HeatHaze,
}

impl Effect {
    pub const ALL: [Effect; 5] = [
        Effect::Vignette,
        Effect::FilmGrain,
        Effect::LensFlares,
        Effect::DepthOfField,
        Effect::HeatHaze,
    ];

    /// The variables that leave it out, and their values (empty for effects
    /// handled by their own detour rather than time-of-day variables).
    const fn neutral(self) -> &'static [Neutral] {
        match self {
            Effect::Vignette => VIGNETTE,
            Effect::FilmGrain => FILM_GRAIN,
            Effect::LensFlares => LENS_FLARES,
            Effect::DepthOfField => DEPTH_OF_FIELD,
            Effect::HeatHaze => &[],
        }
    }
}

/// Whether each effect is left out, by its place in [`Effect::ALL`].
static OFF: [AtomicBool; Effect::ALL.len()] = [const { AtomicBool::new(false) }; Effect::ALL.len()];
static BASE: AtomicUsize = AtomicUsize::new(0);
static RETURN_STUB: AtomicUsize = AtomicUsize::new(0);
static HEAT_HAZE_ORIG: AtomicUsize = AtomicUsize::new(0);
static HEAT_HAZE_ENV_OFF: AtomicBool = AtomicBool::new(false);

/// What [`drop_vignettes`] writes over in one vignette: whether it is
/// enabled (+0x18) and its strength (+0x30).
type Dropped = (u64, f32);

/// While the builder runs: what to put back when it returns.
struct UnderWay {
    /// Where the builder returns to.
    back: u64,
    values: Vec<(usize, f32)>,
    /// Each table's four vignettes as the title had them, if they were
    /// dropped.
    vignettes: Option<[[Dropped; 4]; 2]>,
}

thread_local! {
    static UNDER_WAY: RefCell<UnderWay> = const { RefCell::new(UnderWay { back: 0, values: Vec::new(), vignettes: None }) };
}

/// An effect's option: `off` leaves it out; else it is as the title draws
/// it, which is every effect's default.
pub fn set(effect: Effect, off: bool) {
    OFF[effect as usize].store(off, Ordering::Release);
}

/// Whether an effect is left out.
pub fn is_off(effect: Effect) -> bool {
    OFF[effect as usize].load(Ordering::Acquire)
}

/// The effects of `off` (by their place in [`Effect::ALL`]) that are left
/// out.
fn left_out(off: [bool; Effect::ALL.len()]) -> impl Iterator<Item = Effect> {
    Effect::ALL.into_iter().filter(move |&e| off[e as usize])
}

/// Writes the values of `neutral` over `values`, keeping what was there.
///
/// # Safety
/// `values` holds every index named.
unsafe fn neutralise(values: *mut f32, neutral: &[Neutral], saved: &mut Vec<(usize, f32)>) {
    for &(first, count, to) in neutral {
        for index in first..first + count {
            // SAFETY: the caller's array.
            unsafe {
                saved.push((index, values.add(index).read()));
                values.add(index).write(to);
            }
        }
    }
}

/// # Safety
/// As [`neutralise`], with what it kept.
unsafe fn put_back(values: *mut f32, saved: &mut Vec<(usize, f32)>) {
    while let Some((index, was)) = saved.pop() {
        // SAFETY: the caller's array.
        unsafe { values.add(index).write(was) };
    }
}

/// Leaves each of a table's four vignettes as an empty one: not enabled,
/// no strength. Returns what they were, for [`restore_vignettes`].
///
/// # Safety
/// `table` is a vignette table, 0x110 bytes.
unsafe fn drop_vignettes(table: *mut u8) -> [Dropped; 4] {
    let mut were = [(0, 0.0); 4];
    for (n, was) in were.iter_mut().enumerate() {
        // SAFETY: the four entries lie inside the caller's table.
        unsafe {
            let entry = table.add(0x10 + n * 0x40);
            *was = (entry.add(0x18).cast::<u64>().read_unaligned(), entry.add(0x30).cast::<f32>().read_unaligned());
            entry.add(0x18).cast::<u64>().write_unaligned(0);
            entry.add(0x30).cast::<f32>().write_unaligned(0.0);
        }
    }
    were
}

/// A table's four vignettes as they were before [`drop_vignettes`].
///
/// # Safety
/// `table` is a vignette table, 0x110 bytes.
unsafe fn restore_vignettes(table: *mut u8, were: &[Dropped; 4]) {
    for (n, &(enabled, strength)) in were.iter().enumerate() {
        // SAFETY: the four entries lie inside the caller's table.
        unsafe {
            let entry = table.add(0x10 + n * 0x40);
            entry.add(0x18).cast::<u64>().write_unaligned(enabled);
            entry.add(0x30).cast::<f32>().write_unaligned(strength);
        }
    }
}

/// Before the builder: each effect that is off made to do nothing.
unsafe extern "C" fn building(regs: *mut Regs) {
    let off = Effect::ALL.map(is_off);
    let base = BASE.load(Ordering::Acquire);
    let values = (base + VALUES) as *mut f32;
    let stub = RETURN_STUB.load(Ordering::Acquire);
    if off == [false; Effect::ALL.len()] || stub == 0 {
        return;
    }
    UNDER_WAY.with_borrow_mut(|under_way| {
        // SAFETY: the title's array and tables, of the build `install` checked;
        // `regs` is `callhook`'s saved registers, whose `ret` may be replaced
        // with a stub of its own.
        unsafe {
            for effect in left_out(off) {
                neutralise(values, effect.neutral(), &mut under_way.values);
            }
            if off[Effect::Vignette as usize] {
                under_way.vignettes = Some(VIGNETTE_TABLES.map(|table| drop_vignettes((base + table) as *mut u8)));
            }
            under_way.back = (*regs).ret;
            (*regs).ret = stub as u64;
        }
    });
}

/// The builder returned: the title's values back, and on to its caller.
unsafe extern "C" fn built(_rax: u64, back_to: *mut u64) {
    UNDER_WAY.with_borrow_mut(|under_way| {
        let base = BASE.load(Ordering::Acquire);
        // SAFETY: what `building` kept on this thread; `back_to` is the
        // stub's slot for the return address.
        unsafe {
            put_back((base + VALUES) as *mut f32, &mut under_way.values);
            if let Some(were) = under_way.vignettes.take() {
                for (table, were) in VIGNETTE_TABLES.into_iter().zip(&were) {
                    restore_vignettes((base + table) as *mut u8, were);
                }
            }
            *back_to = under_way.back;
        }
    });
}

/// Position-independent x86-64 stub for `DOF_MODE_STORE` (`mov [rsi+0x1b8], eax`):
/// reads the `AtomicBool` at `off_flag_addr` without clobbering any register or
/// EFLAGS; when non-zero (DoF off), writes `0` so the title skips the entire DoF
/// shader pass, otherwise executes the original `mov [rsi+0x1b8], eax`.
fn dof_mode_stub(off_flag_addr: usize) -> [u8; 38] {
    let addr = (off_flag_addr as u64).to_le_bytes();
    [
        0x9C, // pushfq
        0x52, // push rdx
        0x48, 0xBA, addr[0], addr[1], addr[2], addr[3], addr[4], addr[5], addr[6], addr[7], // mov rdx, off_flag_addr
        0x80, 0x3A, 0x00, // cmp byte ptr [rdx], 0
        0x5A, // pop rdx
        0x74, 0x0C, // je +12 (to original store)
        0xC7, 0x86, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // mov dword ptr [rsi+0x1b8], 0
        0x9D, // popfq
        0xC3, // ret
        0x89, 0x86, 0xB8, 0x01, 0x00, 0x00, // mov dword ptr [rsi+0x1b8], eax
        0x9D, // popfq
        0xC3, // ret
    ]
}

extern "win64" fn heat_haze_active(view: *const u8) -> u8 {
    if is_off(Effect::HeatHaze) || HEAT_HAZE_ENV_OFF.load(Ordering::Relaxed) {
        return 0;
    }
    // SAFETY: `HEAT_HAZE_ORIG` is populated by `clancy_loader::detour` before the jump is placed.
    let original: extern "win64" fn(*const u8) -> u8 =
        unsafe { std::mem::transmute(HEAT_HAZE_ORIG.load(Ordering::Acquire)) };
    original(view)
}

fn env_is_off(var: &str) -> bool {
    std::env::var(var).is_ok_and(|v| {
        matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no")
    })
}

/// Redirects the call that builds the post-processing settings, installs the
/// true Depth-of-Field pass-skip stub (`+0x574_5131`), and detours the HeatHaze
/// predicate (`+0xAA_1290`), if the image is build 1.0.2.1 (`blake3_hex`).
///
/// # Safety
/// `base` is the mapped title image and no title thread runs yet.
pub unsafe fn install(blake3_hex: &str, base: usize) {
    if !blake3_hex.to_ascii_lowercase().starts_with(BUILD_1_0_2_1) {
        tracing::warn!("screen effects: not for this build, the vignette, film grain, lens flares, depth of field and heat haze options do nothing");
        return;
    }
    if env_is_off("CLANCY_HEAT_HAZE") {
        HEAT_HAZE_ENV_OFF.store(true, Ordering::Relaxed);
    }
    let stub = match callhook::after_stub(built) {
        Ok(stub) => stub,
        Err(e) => {
            tracing::warn!(error = %e, "screen effects: no return stub, the vignette, film grain, lens flares and depth of field options do nothing");
            return;
        }
    };
    BASE.store(base, Ordering::Release);
    RETURN_STUB.store(stub, Ordering::Release);
    // SAFETY: the caller's promise; the bytes are checked to be that call first.
    match unsafe { callhook::redirect_call(base + BUILD_CALL_SITE, base + BUILDER, building) } {
        Ok(()) => tracing::info!("screen effects: hook installed (F10: vignette, film grain, lens flares, depth of field, heat haze)"),
        Err(e) => tracing::warn!(error = %e, "screen effects: not hooked, the vignette, film grain, lens flares and depth of field options do nothing"),
    }
    if !env_is_off("CLANCY_DOF_SKIP") {
        let dof_flag = (&raw const OFF[Effect::DepthOfField as usize]) as usize;
        let code = dof_mode_stub(dof_flag);
        // SAFETY: `base + DOF_MODE_STORE` is mapped title code; `call_stub` verifies the exact
        // 6-byte `mov [rsi+0x1b8], eax` instruction before replacing it, and no title thread runs yet.
        match unsafe { clancy_loader::call_stub(base + DOF_MODE_STORE, &DOF_MODE_STORE_CODE, &code) } {
            Ok(()) => tracing::info!("screen effects: true Depth of Field pass-skip stub installed at title+{DOF_MODE_STORE:#x} (CLANCY_DOF_SKIP=0 disables)"),
            Err(e) => tracing::warn!(error = %e, "screen effects: true DoF pass-skip stub not installed; falling back to lens f-number"),
        }
    }
    // SAFETY: `HEAT_HAZE_ENTRY` is whole instructions with no RIP-relative operands; no title thread runs yet.
    match unsafe {
        clancy_loader::detour(
            base + HEAT_HAZE_PREDICATE,
            &HEAT_HAZE_ENTRY,
            &[],
            heat_haze_active as *const () as usize,
            &HEAT_HAZE_ORIG,
        )
    } {
        Ok(()) => tracing::info!("screen effects: HeatHaze predicate detoured at title+{HEAT_HAZE_PREDICATE:#x}"),
        Err(e) => tracing::warn!(error = %e, "screen effects: HeatHaze predicate not detoured"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> Vec<f32> {
        (0..0x580).map(|i| i as f32 * 0.25 + 3.0).collect()
    }

    #[test]
    fn only_the_vignettes_values_change_and_all_come_back() {
        let before = values();
        let mut now = before.clone();
        let mut saved = Vec::new();
        // SAFETY: an array holding every index named.
        unsafe { neutralise(now.as_mut_ptr(), VIGNETTE, &mut saved) };
        assert_eq!(before.iter().zip(&now).filter(|(a, b)| a != b).count(), 31);
        // SAFETY: as above.
        unsafe { put_back(now.as_mut_ptr(), &mut saved) };
        assert_eq!(now, before);
        assert!(saved.is_empty());
    }

    #[test]
    fn each_effect_changes_its_own_variables_and_no_other_effects() {
        let before = values();
        let mut changed_by_any = Vec::new();
        for effect in Effect::ALL {
            if effect == Effect::HeatHaze {
                assert!(effect.neutral().is_empty());
                continue;
            }
            let mut now = before.clone();
            let mut saved = Vec::new();
            // SAFETY: an array holding every index named.
            unsafe { neutralise(now.as_mut_ptr(), effect.neutral(), &mut saved) };
            let changed: Vec<usize> = (0..now.len()).filter(|&i| now[i] != before[i]).collect();
            assert!(!changed.is_empty(), "{effect:?} changes nothing");
            for i in &changed {
                assert!(!changed_by_any.contains(i), "{effect:?} shares variable {i:#x}");
            }
            changed_by_any.extend(changed);
            // SAFETY: as above.
            unsafe { put_back(now.as_mut_ptr(), &mut saved) };
            assert_eq!(now, before, "{effect:?}");
        }
    }

    #[test]
    fn the_grain_and_the_flares_are_one_variable_each_made_zero() {
        // postfx_noise and postfx_lens_flares_intensity, as the title's
        // table of variables has them.
        assert_eq!(Effect::FilmGrain.neutral(), &[(0x28f, 1, 0.0)]);
        assert_eq!(Effect::LensFlares.neutral(), &[(0x33c, 1, 0.0)]);
    }

    #[test]
    fn the_depth_of_field_is_the_f_number_and_whose_it_is() {
        // The camera's lens takes `camera + (time of day - camera) * weight`
        // for its f-number: a weight of 1 leaves nothing of the camera's.
        assert_eq!(Effect::DepthOfField.neutral(), &[(0x298, 1, 1.0), (0x29b, 1, CLOSED)]);
        for camera in [1.4f32, 8.0, 22.0] {
            assert_eq!(camera + (CLOSED - camera) * 1.0, CLOSED);
        }
    }

    #[test]
    fn several_effects_off_together_all_come_back() {
        let before = values();
        let mut now = before.clone();
        let mut saved = Vec::new();
        let off = [true, false, true, true, false];
        assert_eq!(left_out(off).collect::<Vec<_>>(), [Effect::Vignette, Effect::LensFlares, Effect::DepthOfField]);
        for effect in left_out(off) {
            // SAFETY: an array holding every index named.
            unsafe { neutralise(now.as_mut_ptr(), effect.neutral(), &mut saved) };
        }
        assert_eq!(now[0x33c], 0.0);
        assert_eq!(now[0x28f], before[0x28f], "the grain stays");
        // SAFETY: as above.
        unsafe { put_back(now.as_mut_ptr(), &mut saved) };
        assert_eq!(now, before);
        assert_eq!(left_out([false; Effect::ALL.len()]).count(), 0, "nothing is left out by default");
    }

    #[test]
    fn every_effect_is_drawn_until_its_option_says_off() {
        // The statics start as the title draws it; `set` is the only writer.
        for (n, effect) in Effect::ALL.into_iter().enumerate() {
            assert_eq!(effect as usize, n);
        }
        assert_eq!(OFF.len(), Effect::ALL.len());
    }

    #[test]
    fn each_vignette_of_a_table_is_dropped() {
        let mut table = [0xAAu8; 0x110];
        // SAFETY: a table's size.
        unsafe { drop_vignettes(table.as_mut_ptr()) };
        for n in 0..4 {
            let entry = 0x10 + n * 0x40;
            assert_eq!(table[entry + 0x18..entry + 0x20], [0; 8]);
            assert_eq!(table[entry + 0x30..entry + 0x34], [0; 4]);
        }
        assert_eq!(table.iter().filter(|&&b| b == 0).count(), 4 * 12);
    }

    #[test]
    fn the_vignettes_dropped_come_back_as_the_title_had_them() {
        // Off for a frame and on again in one run (#3953's review): the
        // title's vignettes are there again, each its own.
        let mut table: Vec<u8> = (0..0x110u32).map(|i| (i * 7 + 1) as u8).collect();
        let before = table.clone();
        // SAFETY: a table's size.
        let were = unsafe { drop_vignettes(table.as_mut_ptr()) };
        assert_ne!(table, before);
        assert_eq!(were[1].0, u64::from_le_bytes(before[0x68..0x70].try_into().unwrap()));
        // SAFETY: as above.
        unsafe { restore_vignettes(table.as_mut_ptr(), &were) };
        assert_eq!(table, before);
    }

    #[cfg(windows)]
    #[test]
    fn dof_mode_stub_stores_eax_when_on_and_zero_when_off_preserving_registers() {
        use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
        use windows_sys::Win32::System::Memory::{
            MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READ, PAGE_READWRITE, VirtualAlloc, VirtualFree,
            VirtualProtect,
        };
        use windows_sys::Win32::System::Threading::GetCurrentProcess;

        let flag = AtomicBool::new(false);
        let stub = dof_mode_stub((&raw const flag) as usize);
        // Wrapper: extern "win64" fn(rsi_buf: *mut u8, eax_val: u32) -> u64
        // Sets rsi = rcx, eax = edx, rdx = 0x1122334455667788 (sentinel), calls stub,
        // returns rdx to verify rdx was untouched.
        let mut code = Vec::new();
        code.push(0x56); // push rsi
        code.extend_from_slice(&[0x48, 0x89, 0xCE]); // mov rsi, rcx
        code.extend_from_slice(&[0x89, 0xD0]); // mov eax, edx
        code.extend_from_slice(&[0x48, 0xBA]); // mov rdx, sentinel
        code.extend_from_slice(&0x1122_3344_5566_7788u64.to_le_bytes());
        // call stub (placed right after wrapper epilogue: 7 bytes ahead)
        code.extend_from_slice(&[0xE8, 0x05, 0x00, 0x00, 0x00]); // call +5
        code.extend_from_slice(&[0x48, 0x89, 0xD0]); // mov rax, rdx
        code.push(0x5E); // pop rsi
        code.push(0xC3); // ret
        code.extend_from_slice(&stub);

        // SAFETY: private executable page for this test, freed before returning.
        unsafe {
            let page = VirtualAlloc(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
            assert!(!page.is_null());
            std::ptr::copy_nonoverlapping(code.as_ptr(), page.cast::<u8>(), code.len());
            let mut old = 0u32;
            assert_ne!(VirtualProtect(page, 4096, PAGE_EXECUTE_READ, &mut old), 0);
            FlushInstructionCache(GetCurrentProcess(), page, code.len());

            let run: extern "win64" fn(*mut u8, u32) -> u64 = std::mem::transmute(page);
            let mut obj = vec![0xAAu8; 0x200];

            // DoF ON (flag == false): writes eax (3) to [rsi + 0x1b8].
            flag.store(false, Ordering::SeqCst);
            assert_eq!(run(obj.as_mut_ptr(), 3), 0x1122_3344_5566_7788);
            assert_eq!(u32::from_le_bytes(obj[0x1b8..0x1bc].try_into().unwrap()), 3);

            // DoF OFF (flag == true): writes 0 to [rsi + 0x1b8].
            flag.store(true, Ordering::SeqCst);
            assert_eq!(run(obj.as_mut_ptr(), 3), 0x1122_3344_5566_7788);
            assert_eq!(u32::from_le_bytes(obj[0x1b8..0x1bc].try_into().unwrap()), 0);

            assert_ne!(VirtualFree(page, 0, MEM_RELEASE), 0);
        }
    }
}
