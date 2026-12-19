//! Fixes the startup race where saved HDR calibration applies before the
//! renderer's init stage 2 registers its settings listener (`CLANCY_HDR_CALIBRATION_FIX`,
//! on by default whenever HDR output is active).
//!
//! Adapted from PengVIn (GPL-3.0-or-later, `crates/pengvin-loader/src/hdr_calibration.rs`).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const BUILD_1_0_2_1: &str = "b99f876b74d4a77f";

const FN_UPDATE_RVA: usize = 0x00ca_b420;
const FN_PENDING_APPLY_RVA: usize = 0x0224_6720;
const FN_RENDER_INIT_RVA: usize = 0x01e7_77e0;
const RENDER_INIT_LISTENERS_STAGE: u32 = 2;

const OFF_PENDING_FLAG: usize = 0x2488;
const OFF_PENDING_BLOCK: usize = 0x0F40;
const OFF_HDR_CALIBRATION: usize = 0x0484;
const HOLD_LIMIT: Duration = Duration::from_secs(20);

static ORIG_UPDATE: AtomicUsize = AtomicUsize::new(0);
static ORIG_PENDING_APPLY: AtomicUsize = AtomicUsize::new(0);
static ORIG_RENDER_INIT: AtomicUsize = AtomicUsize::new(0);
static LISTENERS_READY: AtomicBool = AtomicBool::new(false);
static HELD_SINCE: OnceLock<Instant> = OnceLock::new();
static HELD_NOW: AtomicBool = AtomicBool::new(false);
static HELD_APPLIED: AtomicBool = AtomicBool::new(false);

fn enabled() -> bool {
    !std::env::var("CLANCY_HDR_CALIBRATION_FIX").is_ok_and(|v| {
        matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no")
    })
}

/// True while a saved profile is held waiting for renderer init stage 2.
pub fn holding() -> bool {
    HELD_SINCE.get().is_some() && !LISTENERS_READY.load(Ordering::Acquire)
}

/// Called right after `SettingsManager::update` returns (either by our own detour
/// or by diagnostics' `settings_updated` detour) to re-raise the pending flag while
/// the profile is held.
pub fn after_update(manager: usize) {
    if HELD_NOW.swap(false, Ordering::AcqRel) && manager > 0x10000 {
        // SAFETY: `manager` is the title's `SettingsManager`; `OFF_PENDING_FLAG` is its pending byte.
        unsafe { ((manager + OFF_PENDING_FLAG) as *mut u8).write_volatile(1) };
    }
}

fn pending_hdr(manager: usize) -> u32 {
    unsafe { ((manager + OFF_PENDING_BLOCK + OFF_HDR_CALIBRATION) as *const u32).read_unaligned() }
}

unsafe extern "win64" fn hk_pending_apply(manager: usize) -> u64 {
    let orig: extern "win64" fn(usize) -> u64 =
        unsafe { std::mem::transmute(ORIG_PENDING_APPLY.load(Ordering::Acquire)) };
    if manager <= 0x10000 {
        return orig(manager);
    }
    if LISTENERS_READY.load(Ordering::Acquire) {
        if HELD_SINCE.get().is_some() && !HELD_APPLIED.swap(true, Ordering::AcqRel) {
            tracing::info!(
                hdr_calibration = pending_hdr(manager),
                "HDR calibration: applying held profile now that renderer listeners registered"
            );
        }
        return orig(manager);
    }
    let since = *HELD_SINCE.get_or_init(|| {
        tracing::info!(
            hdr_calibration = pending_hdr(manager),
            "HDR calibration: holding saved settings until renderer init stage 2 registers listeners"
        );
        Instant::now()
    });
    if since.elapsed() >= HOLD_LIMIT {
        LISTENERS_READY.store(true, Ordering::Release);
        tracing::warn!("HDR calibration: renderer init stage 2 timed out; applying held settings now");
        return orig(manager);
    }
    HELD_NOW.store(true, Ordering::Release);
    0
}

unsafe extern "win64" fn hk_update(manager: usize) -> u64 {
    let orig: extern "win64" fn(usize) -> u64 =
        unsafe { std::mem::transmute(ORIG_UPDATE.load(Ordering::Acquire)) };
    let result = orig(manager);
    after_update(manager);
    result
}

unsafe extern "win64" fn hk_render_init(stage: u32) -> u64 {
    let orig: extern "win64" fn(u32) -> u64 =
        unsafe { std::mem::transmute(ORIG_RENDER_INIT.load(Ordering::Acquire)) };
    let result = orig(stage);
    if stage == RENDER_INIT_LISTENERS_STAGE && !LISTENERS_READY.swap(true, Ordering::AcqRel) {
        tracing::info!(
            held = HELD_SINCE.get().is_some(),
            "HDR calibration: renderer init stage 2 registered listeners"
        );
    }
    result
}

/// Installs the HDR calibration startup-race fix on build 1.0.2.1.
/// Pass `hook_update = false` if another detour already wraps `SettingsManager::update`
/// and invokes [`after_update`].
///
/// # Safety
/// `base` maps the title image of `size` bytes and no title thread runs yet.
pub unsafe fn install(blake3_hex: &str, base: usize, size: usize, hook_update: bool) {
    if !enabled() {
        tracing::info!("HDR calibration fix: disabled (CLANCY_HDR_CALIBRATION_FIX=0)");
        return;
    }
    if !blake3_hex.to_ascii_lowercase().starts_with(BUILD_1_0_2_1) {
        return;
    }
    let mut hooks: Vec<(&str, usize, &[u8], usize, &AtomicUsize)> = Vec::with_capacity(3);
    if hook_update {
        hooks.push((
            "SettingsManager::update",
            FN_UPDATE_RVA,
            &[0x56, 0x48, 0x83, 0xEC, 0x20],
            hk_update as *const () as usize,
            &ORIG_UPDATE,
        ));
    }
    hooks.push((
        "SettingsManager::pending_apply",
        FN_PENDING_APPLY_RVA,
        &[0x80, 0xB9, 0x8B, 0x24, 0x00, 0x00, 0x00],
        hk_pending_apply as *const () as usize,
        &ORIG_PENDING_APPLY,
    ));
    hooks.push((
        "renderer init",
        FN_RENDER_INIT_RVA,
        &[0x41, 0x56, 0x56, 0x57, 0x53],
        hk_render_init as *const () as usize,
        &ORIG_RENDER_INIT,
    ));
    for (name, rva, displaced, hook, original) in hooks {
        let placed = if rva + displaced.len() > size {
            Err(crate::DetourError::OtherCode(base + rva))
        } else {
            // SAFETY: whole instructions with no RIP-relative operands; no title thread runs yet.
            unsafe { crate::detour(base + rva, displaced, &[], hook, original) }
        };
        if let Err(error) = placed {
            LISTENERS_READY.store(true, Ordering::Release);
            tracing::warn!(name, %error, "HDR calibration fix: not installed");
            return;
        }
    }
    tracing::info!(
        "HDR calibration fix: saved profile waits for renderer settings listeners (CLANCY_HDR_CALIBRATION_FIX=0 disables)"
    );
}
