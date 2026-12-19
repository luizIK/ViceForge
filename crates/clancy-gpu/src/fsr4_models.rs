//! Selector for which FSR 4 neural network AMD's `amd_fidelityfx_upscaler_dx12.dll`
//! instantiates (`CLANCY_FSR4_MODEL`: `auto`, `fp8`, `int8`, `int8_rdna2`, `lite`).
//!
//! Adapted from PengVIn (GPL-3.0-or-later, `crates/pengvin-hle/src/modules/fidelityfx/models.rs`)
//! for Windows D3D12 (`VirtualProtect` + `FlushInstructionCache`).
//!
//! AMD's upscaler DLL registers four FSR 4 providers under the same version ("4.1.2"):
//! - `ffxProvider_FSR4` (FP8, RDNA 4)
//! - `ffxProvider_FSR4_Int8` (INT8, RDNA 3)
//! - `ffxProvider_FSR4_Int8_Navi2` (INT8, RDNA 2)
//! - `ffxProvider_FSR4Lite_Int8` (Lite INT8, fast on DP4a / RDNA 2 & APUs)
//!
//! When creating a context or enumerating versions for a device, the DLL invokes each
//! provider's `CanProvide` virtual method (vtable slot 2) in order and selects the first
//! provider that returns non-zero. By locating the four MSVC x64 RTTI vtables and
//! patching slot 2, `auto` delegates to AMD's original check while an explicit choice
//! (`lite`, `int8_rdna2`, `int8`, `fp8`) lets only that provider answer yes.

use std::cell::Cell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};

use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// FSR 4 neural network provider choice (`CLANCY_FSR4_MODEL`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Fsr4Model {
    /// AMD's own choice for the card.
    #[default]
    Auto = 0,
    Fp8 = 1,
    Int8 = 2,
    /// Full INT8 network built for RDNA 2.
    Int8Rdna2 = 3,
    /// Lightweight INT8 network (much faster on RDNA 2 DP4a cards like RX 6600).
    Lite = 4,
}

impl Fsr4Model {
    pub const ALL: [Self; 5] = [Self::Auto, Self::Fp8, Self::Int8, Self::Int8Rdna2, Self::Lite];

    /// Short tag shown in logs and the performance overlay.
    pub fn short(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Fp8 => "fp8",
            Self::Int8 => "int8",
            Self::Int8Rdna2 => "int8_rdna2",
            Self::Lite => "lite",
        }
    }

    /// Parses a `CLANCY_FSR4_MODEL` value (case-insensitive).
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "auto" | "default" => Some(Self::Auto),
            "fp8" => Some(Self::Fp8),
            "int8" => Some(Self::Int8),
            "int8_rdna2" | "int8-rdna2" | "rdna2" | "navi2" => Some(Self::Int8Rdna2),
            "lite" | "fsr4_lite" | "fsr4-lite" | "4_lite" => Some(Self::Lite),
            _ => None,
        }
    }

    fn from_u8(v: u8) -> Self {
        Self::ALL.get(usize::from(v)).copied().unwrap_or_default()
    }
}

/// The providers' MSVC x64 RTTI class names, in the order the DLL tries them.
const PROVIDERS: [(Fsr4Model, &[u8]); 4] = [
    (Fsr4Model::Fp8, b".?AVffxProvider_FSR4@@\0"),
    (Fsr4Model::Int8, b".?AVffxProvider_FSR4_Int8@@\0"),
    (Fsr4Model::Int8Rdna2, b".?AVffxProvider_FSR4_Int8_Navi2@@\0"),
    (Fsr4Model::Lite, b".?AVffxProvider_FSR4Lite_Int8@@\0"),
];

/// Vtable slot index of `CanProvide(this, desc)` in each provider's vtable.
const CHECK_SLOT: usize = 2;

static CHOSEN: AtomicU8 = AtomicU8::new(Fsr4Model::Auto as u8);
static ENV_INIT: OnceLock<()> = OnceLock::new();
static ORIGINAL: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];
static HOOKED: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// Model pinned for the duration of a `versions` + `create` call on this thread.
    static PINNED: Cell<Option<Fsr4Model>> = const { Cell::new(None) };
    /// First provider that answered yes while `PINNED` was set.
    static SEEN: Cell<Option<Fsr4Model>> = const { Cell::new(None) };
}

fn ensure_env_loaded() {
    ENV_INIT.get_or_init(|| {
        if let Ok(raw) = std::env::var("CLANCY_FSR4_MODEL") {
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                match Fsr4Model::parse(trimmed) {
                    Some(model) => {
                        CHOSEN.store(model as u8, Ordering::SeqCst);
                        tracing::info!(model = model.short(), "FSR 4: model requested via CLANCY_FSR4_MODEL");
                    }
                    None => {
                        tracing::warn!(
                            value = trimmed,
                            "FSR 4: unknown CLANCY_FSR4_MODEL (expected auto, fp8, int8, int8_rdna2, lite); keeping auto"
                        );
                    }
                }
            }
        }
    });
}

/// Whether the loaded upscaler DLL's provider vtables were hooked.
pub fn hooked() -> bool {
    HOOKED.load(Ordering::SeqCst)
}

/// Overrides the chosen model programmatically.
pub fn choose(model: Fsr4Model) {
    ensure_env_loaded();
    CHOSEN.store(model as u8, Ordering::SeqCst);
}

/// The currently selected FSR 4 model.
pub fn chosen() -> Fsr4Model {
    ensure_env_loaded();
    Fsr4Model::from_u8(CHOSEN.load(Ordering::SeqCst))
}

/// Runs `make` under a pinned model choice and returns `(result, provider_that_answered_yes)`.
pub(crate) fn making<R>(make: impl FnOnce() -> R) -> (R, Option<Fsr4Model>) {
    let model = chosen();
    PINNED.set(Some(model));
    SEEN.set(None);
    let result = make();
    let seen = SEEN.get();
    PINNED.set(None);
    SEEN.set(None);
    (result, seen)
}

type Check = unsafe extern "win64" fn(this: usize, desc: usize) -> u8;

/// Whether the provider of `own` answers yes, given `chosen` and AMD's original check.
fn answer(chosen: Fsr4Model, own: Fsr4Model, amd: impl FnOnce() -> bool) -> bool {
    match chosen {
        Fsr4Model::Auto => amd(),
        // FP8 requires hardware FP8 matrices: let AMD's own device check validate it.
        Fsr4Model::Fp8 => own == Fsr4Model::Fp8 && amd(),
        other => own == other,
    }
}

fn check(index: usize, this: usize, desc: usize) -> u8 {
    let own = PROVIDERS[index].0;
    let original = ORIGINAL[index].load(Ordering::SeqCst);
    // SAFETY: `original` is the DLL's own `CanProvide` read from this vtable slot before patching.
    let amd = || original != 0 && unsafe { std::mem::transmute::<usize, Check>(original)(this, desc) } != 0;
    if desc == 0 || !hooked() {
        return u8::from(amd());
    }
    let pinned = PINNED.get();
    let yes = answer(pinned.unwrap_or_else(chosen), own, amd);
    if yes && pinned.is_some() && SEEN.get().is_none() {
        SEEN.set(Some(own));
    }
    u8::from(yes)
}

unsafe extern "win64" fn check_fp8(this: usize, desc: usize) -> u8 {
    check(0, this, desc)
}
unsafe extern "win64" fn check_int8(this: usize, desc: usize) -> u8 {
    check(1, this, desc)
}
unsafe extern "win64" fn check_int8_rdna2(this: usize, desc: usize) -> u8 {
    check(2, this, desc)
}
unsafe extern "win64" fn check_lite(this: usize, desc: usize) -> u8 {
    check(3, this, desc)
}

const CHECKS: [Check; 4] = [check_fp8, check_int8, check_int8_rdna2, check_lite];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Section {
    rva: usize,
    size: usize,
}

fn u16_at(image: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(image.get(at..at + 2)?.try_into().ok()?))
}
fn u32_at(image: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(image.get(at..at + 4)?.try_into().ok()?))
}
fn u64_at(image: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(image.get(at..at + 8)?.try_into().ok()?))
}

/// Locates a named section in a mapped PE32+ image.
fn section(image: &[u8], name: &[u8]) -> Option<Section> {
    let nt = u32_at(image, 0x3c)? as usize;
    let count = usize::from(u16_at(image, nt + 6)?);
    let optional = usize::from(u16_at(image, nt + 20)?);
    let table = nt + 24 + optional;
    (0..count).map(|i| table + i * 40).find_map(|at| {
        let raw = image.get(at..at + 8)?;
        let len = raw.iter().position(|&b| b == 0).unwrap_or(8);
        (&raw[..len] == name).then(|| Section {
            size: u32_at(image, at + 8).unwrap_or(0) as usize,
            rva: u32_at(image, at + 12).unwrap_or(0) as usize,
        })
    })
}

/// Finds the RVA of vtable slot `CHECK_SLOT` for an MSVC x64 RTTI class name:
/// `TypeDescriptor` (name at +0x10) -> `RTTICompleteObjectLocator` in `.rdata`
/// (signature=1, offset=0, type_desc_rva at +0x0c, self_rva at +0x14) -> pointer
/// immediately preceding the vtable in `.rdata`.
fn check_slot(image: &[u8], base: u64, rdata: Section, class: &[u8]) -> Option<usize> {
    let rdata_end = (rdata.rva + rdata.size).min(image.len());
    let names = image
        .windows(class.len())
        .enumerate()
        .filter(|(_, w)| *w == class)
        .map(|(at, _)| at);
    names
        .filter_map(|name| u32::try_from(name.checked_sub(0x10)?).ok())
        .find_map(|descriptor| {
            let locator = (rdata.rva..=rdata_end.checked_sub(0x18)?)
                .step_by(4)
                .find(|&at| {
                    u32_at(image, at) == Some(1)
                        && u32_at(image, at + 4) == Some(0)
                        && u32_at(image, at + 0xc) == Some(descriptor)
                        && u32_at(image, at + 0x14) == u32::try_from(at).ok()
                })?;
            let pointer = base + locator as u64;
            let meta = (rdata.rva..=rdata_end.checked_sub(8)?)
                .step_by(8)
                .find(|&at| u64_at(image, at) == Some(pointer))?;
            let slot = meta + 8 + CHECK_SLOT * 8;
            (slot + 8 <= rdata_end).then_some(slot)
        })
}

/// Patches the four FSR 4 provider vtables in the mapped `amd_fidelityfx_upscaler_dx12.dll`
/// at `base`. Safe to call more than once; returns `Err` cleanly if another DLL version
/// does not contain all four providers.
///
/// # Safety
/// `base` must be the mapped `HMODULE` of `amd_fidelityfx_upscaler_dx12.dll`, with no
/// FidelityFX context creation currently executing on another thread.
pub unsafe fn hook(base: usize) -> Result<(), String> {
    ensure_env_loaded();
    if HOOKED.load(Ordering::SeqCst) {
        return Ok(());
    }
    if base == 0 {
        return Err("null module base".into());
    }
    // SAFETY: mapped PE headers of the loaded DLL.
    let headers = unsafe { std::slice::from_raw_parts(base as *const u8, 0x1000) };
    let nt = u32_at(headers, 0x3c).ok_or("no PE header")? as usize;
    let size = u32_at(headers, nt + 24 + 56).ok_or("no SizeOfImage")? as usize;
    // SAFETY: whole mapped DLL image is readable.
    let image = unsafe { std::slice::from_raw_parts(base as *const u8, size) };
    let rdata = section(image, b".rdata").ok_or("no .rdata section")?;
    let text = section(image, b".text").ok_or("no .text section")?;
    let mut slots = [0usize; 4];
    for (i, (model, class)) in PROVIDERS.iter().enumerate() {
        slots[i] = check_slot(image, base as u64, rdata, class)
            .ok_or_else(|| format!("no {model:?} provider in the upscaler DLL"))?;
        let original = u64_at(image, slots[i]).unwrap_or(0) as usize;
        if !(base + text.rva..base + text.rva + text.size).contains(&original) {
            return Err(format!("the {model:?} provider's check is outside .text: {original:#x}"));
        }
    }
    for (i, slot) in slots.into_iter().enumerate() {
        let at = base + slot;
        // SAFETY: validated vtable slot inside `.rdata`; temporarily made writable to swap pointer.
        unsafe {
            let mut old_protect = 0u32;
            if VirtualProtect(at as *const _, 8, PAGE_READWRITE, &mut old_protect) == 0 {
                return Err(format!(
                    "VirtualProtect failed on {:?} provider slot ({})",
                    PROVIDERS[i].0,
                    std::io::Error::last_os_error()
                ));
            }
            let ptr = at as *mut usize;
            let orig = ptr.read();
            ORIGINAL[i].store(orig, Ordering::SeqCst);
            ptr.write(CHECKS[i] as usize);
            let mut tmp = 0u32;
            VirtualProtect(at as *const _, 8, old_protect, &mut tmp);
            FlushInstructionCache(GetCurrentProcess(), at as *const _, 8);
        }
    }
    HOOKED.store(true, Ordering::SeqCst);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_recognizes_all_model_names() {
        assert_eq!(Fsr4Model::parse("auto"), Some(Fsr4Model::Auto));
        assert_eq!(Fsr4Model::parse("DEFAULT"), Some(Fsr4Model::Auto));
        assert_eq!(Fsr4Model::parse("fp8"), Some(Fsr4Model::Fp8));
        assert_eq!(Fsr4Model::parse("int8"), Some(Fsr4Model::Int8));
        assert_eq!(Fsr4Model::parse("int8_rdna2"), Some(Fsr4Model::Int8Rdna2));
        assert_eq!(Fsr4Model::parse("rdna2"), Some(Fsr4Model::Int8Rdna2));
        assert_eq!(Fsr4Model::parse("lite"), Some(Fsr4Model::Lite));
        assert_eq!(Fsr4Model::parse("4_lite"), Some(Fsr4Model::Lite));
        assert_eq!(Fsr4Model::parse("unknown"), None);
    }

    #[test]
    fn a_chosen_network_is_the_only_provider_that_answers_yes() {
        use Fsr4Model::*;
        let cases: [(Fsr4Model, [bool; 4], [bool; 4]); 7] = [
            (Auto, [true, false, false, false], [true, false, false, false]),
            (Auto, [false, true, false, false], [false, true, false, false]),
            (Fp8, [true, false, false, false], [true, false, false, false]),
            (Fp8, [false, true, false, false], [false, false, false, false]),
            (Int8, [true, false, false, false], [false, true, false, false]),
            (Int8Rdna2, [true, true, false, false], [false, false, true, false]),
            (Lite, [true, false, false, false], [false, false, false, true]),
        ];
        for (chosen, amd, want) in cases {
            let got: Vec<bool> = PROVIDERS
                .iter()
                .zip(amd)
                .map(|((own, _), amd)| answer(chosen, *own, || amd))
                .collect();
            assert_eq!(got, want, "{chosen:?} with AMD answering {amd:?}");
        }
        // Explicit INT8/Lite choices bypass AMD's card family gate.
        for chosen in [Int8, Int8Rdna2, Lite] {
            for (own, _) in PROVIDERS {
                let _ = answer(chosen, own, || panic!("AMD check should not run for {own:?} when {chosen:?} chosen"));
            }
        }
    }

    fn fake_image(class: &[u8]) -> (Vec<u8>, u64, usize) {
        let base = 0x1_8000_0000u64;
        let mut image = vec![0u8; 0x4000];
        let nt = 0x80;
        image[0x3c..0x40].copy_from_slice(&(nt as u32).to_le_bytes());
        image[nt + 6..nt + 8].copy_from_slice(&2u16.to_le_bytes());
        image[nt + 20..nt + 22].copy_from_slice(&0xf0u16.to_le_bytes());
        let table = nt + 24 + 0xf0;
        for (i, (name, rva)) in [(&b".rdata"[..], 0x1000u32), (b".data", 0x3000)].into_iter().enumerate() {
            let at = table + i * 40;
            image[at..at + name.len()].copy_from_slice(name);
            image[at + 8..at + 12].copy_from_slice(&0x1000u32.to_le_bytes());
            image[at + 12..at + 16].copy_from_slice(&rva.to_le_bytes());
        }
        // Decoy name without a matching locator earlier in the image.
        image[0x1800..0x1800 + class.len()].copy_from_slice(class);
        let descriptor = 0x3100usize;
        image[descriptor + 0x10..descriptor + 0x10 + class.len()].copy_from_slice(class);
        let locator = 0x1200usize;
        image[locator..locator + 4].copy_from_slice(&1u32.to_le_bytes());
        image[locator + 0xc..locator + 0x10].copy_from_slice(&(descriptor as u32).to_le_bytes());
        image[locator + 0x14..locator + 0x18].copy_from_slice(&(locator as u32).to_le_bytes());
        let meta = 0x1400usize;
        image[meta..meta + 8].copy_from_slice(&(base + locator as u64).to_le_bytes());
        (image, base, meta + 8 + CHECK_SLOT * 8)
    }

    #[test]
    fn the_check_slot_is_found_through_the_class_rtti() {
        let class = PROVIDERS[3].1;
        let (image, base, slot) = fake_image(class);
        let rdata = section(&image, b".rdata").expect(".rdata");
        assert_eq!(rdata, Section { rva: 0x1000, size: 0x1000 });
        assert_eq!(check_slot(&image, base, rdata, class), Some(slot));
        assert_eq!(check_slot(&image, base, rdata, PROVIDERS[0].1), None);
    }
}
