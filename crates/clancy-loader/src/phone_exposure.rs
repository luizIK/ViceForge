//! Prevents the half-stop auto-exposure flash when opening or closing the in-game
//! phone (`CLANCY_PHONE_EXPOSURE_FIX`, on by default).
//!
//! When the phone opens (`_SET_TIMECYCLE_MODIFIER_BY_HASH` with `0x89fc4a95`) or
//! closes (`CLEAR_TIMECYCLE_MODIFIER`), the title writes `3` into the auto-exposure
//! history reset counter (`+0x765_9800`), causing auto-exposure to snap abruptly
//! instead of easing smoothly. Around the phone's modifier only, this hook restores
//! the counter to its prior value while keeping all camera-cut resets untouched.
//!
//! Adapted from PengVIn (GPL-3.0-or-later, `crates/pengvin-loader/src/phone_exposure.rs`).

use std::sync::atomic::Ordering::{Acquire, Relaxed};
use std::sync::atomic::{AtomicI32, AtomicU32, AtomicUsize};

const BUILD_1_0_2_1: &str = "b99f876b74d4a77f";

const SET: usize = 0x03c2_3680;
const SET_HEAD: [u8; 6] = [0x48, 0x83, 0xec, 0x28, 0x89, 0xca];
const CLEAR: usize = 0x03c3_5f40;
const CLEAR_HEAD: [u8; 10] = [0x48, 0xb8, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x80, 0x3f];
const COUNTER: usize = 0x0765_9800;
const SCRIPT_MODIFIER: usize = 0x0ab4_bb04;
const REQUEST: u32 = 3;
const PHONE: u32 = 0x89fc_4a95;

static ORIG_SET: AtomicUsize = AtomicUsize::new(0);
static ORIG_CLEAR: AtomicUsize = AtomicUsize::new(0);
static BASE: AtomicUsize = AtomicUsize::new(0);
static PHONE_INDEX: AtomicI32 = AtomicI32::new(-1);

fn fnv1a_64(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

fn enabled() -> bool {
    !std::env::var("CLANCY_PHONE_EXPOSURE_FIX").is_ok_and(|v| {
        matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no")
    })
}

fn keep_counter(counter: &AtomicU32, phone: bool, call: impl FnOnce()) {
    let before = counter.load(Relaxed);
    call();
    if phone {
        let _ = counter.compare_exchange(REQUEST, before, Relaxed, Relaxed);
    }
}

fn is_phone(current: i32, phone: i32) -> bool {
    current >= 0 && current == phone
}

fn counter(base: usize) -> &'static AtomicU32 {
    // SAFETY: aligned u32 global in the title's mapped image.
    unsafe { AtomicU32::from_ptr((base + COUNTER) as *mut u32) }
}

fn script_modifier(base: usize) -> i32 {
    // SAFETY: i32 global in the title's mapped image.
    unsafe { ((base + SCRIPT_MODIFIER) as *const i32).read_volatile() }
}

unsafe extern "win64" fn set(hash: u32) -> u64 {
    let title: unsafe extern "win64" fn(u32) -> u64 = unsafe { std::mem::transmute(ORIG_SET.load(Acquire)) };
    let base = BASE.load(Relaxed);
    let mut made = 0;
    keep_counter(counter(base), hash == PHONE, || made = unsafe { title(hash) });
    if hash == PHONE {
        PHONE_INDEX.store(script_modifier(base), Relaxed);
    }
    made
}

unsafe extern "win64" fn clear() -> u64 {
    let title: unsafe extern "win64" fn() -> u64 = unsafe { std::mem::transmute(ORIG_CLEAR.load(Acquire)) };
    let base = BASE.load(Relaxed);
    let phone = is_phone(script_modifier(base), PHONE_INDEX.load(Relaxed));
    let mut made = 0;
    keep_counter(counter(base), phone, || made = unsafe { title() });
    made
}

/// Installs the phone auto-exposure smoothing hooks on build 1.0.2.1.
///
/// # Safety
/// `base` maps the title image of `size` bytes and no title thread runs yet.
pub unsafe fn install(blake3_hex: &str, base: usize, size: usize) {
    if !enabled() {
        tracing::info!("phone exposure fix: disabled (CLANCY_PHONE_EXPOSURE_FIX=0)");
        return;
    }
    if !blake3_hex.to_ascii_lowercase().starts_with(BUILD_1_0_2_1) {
        return;
    }
    let regions = [
        (SET, 0x30, 0x2ed4_31b6_379c_cea2),
        (CLEAR, 0x2c, 0xac2b_57c5_5cde_c7c1),
        (0x05b7_d8f0, 7, 0x6479_7bed_5051_5227),
        (0x0555_30a0, 0x1a5, 0x9e59_3af1_0098_09ac),
    ];
    for (at, len, hash) in regions {
        if at + len > size
            || fnv1a_64(unsafe { std::slice::from_raw_parts((base + at) as *const u8, len) }) != hash
        {
            tracing::warn!(at = format_args!("{at:#x}"), "phone exposure fix: code hash mismatch; skipped");
            return;
        }
    }
    BASE.store(base, Relaxed);
    let hooks: [(usize, &[u8], usize, &AtomicUsize); 2] = [
        (SET, &SET_HEAD, set as *const () as usize, &ORIG_SET),
        (CLEAR, &CLEAR_HEAD, clear as *const () as usize, &ORIG_CLEAR),
    ];
    for (at, head, hook, original) in hooks {
        // SAFETY: whole instructions with no RIP-relative operands, verified above; no title thread runs yet.
        if let Err(error) = unsafe { crate::detour(base + at, head, &[], hook, original) } {
            tracing::warn!(%error, "phone exposure fix: could not detour");
            return;
        }
    }
    tracing::info!(
        "phone exposure fix: phone modifier preserves smooth auto-exposure easing (CLANCY_PHONE_EXPOSURE_FIX=0 disables)"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_request_restores_previous_counter() {
        let cases = [
            ("nothing pending", true, 0, REQUEST, 0),
            ("cut reset pending", true, 2, REQUEST, 2),
            ("other modifier", false, 0, REQUEST, REQUEST),
            ("counted down mid-call", true, 0, 2, 2),
        ];
        for (name, phone, before, after, want) in cases {
            let c = AtomicU32::new(before);
            keep_counter(&c, phone, || c.store(after, Relaxed));
            assert_eq!(c.load(Relaxed), want, "{name}");
        }
    }

    #[test]
    fn only_phone_modifier_matches() {
        assert!(is_phone(3553, 3553));
        assert!(!is_phone(63, 3553));
        assert!(!is_phone(-1, -1));
    }
}
