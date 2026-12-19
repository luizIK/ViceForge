//! Fixes underwater glass rendering solid black (`#2158`, `CLANCY_GLASS_SCENE_FIX`,
//! on by default).
//!
//! When the camera is underwater, the title binds a quarter-size copy of the scene
//! for glass refraction, then tests the pass type (`+0x20_5046`) and overwrites it
//! with its default black texture. Replacing that 8-byte test with one that also
//! inspects the setup's quarter-copy flag (`dil`) keeps the bound scene copy intact.
//!
//! Adapted from PengVIn (GPL-3.0-or-later, `apps/pengvin/src/glass_scene.rs`).

const BUILD_1_0_2_1: &str = "b99f876b74d4a77f";

const DEFAULT_TEST_RVA: usize = 0x0020_5046;
/// `mov eax, esi; or eax, 0x20; cmp eax, 0x2B`
const TITLE_CODE: [u8; 8] = [0x89, 0xF0, 0x83, 0xC8, 0x20, 0x83, 0xF8, 0x2B];
/// `lea eax, [rsi-0xB]; and al, 0xDF; or al, dil`
const KEEP_CODE: [u8; 8] = [0x8D, 0x46, 0xF5, 0x24, 0xDF, 0x40, 0x08, 0xF8];

fn enabled() -> bool {
    !std::env::var("CLANCY_GLASS_SCENE_FIX").is_ok_and(|v| {
        matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no")
    })
}

/// Applies the underwater glass fix on build 1.0.2.1.
///
/// # Safety
/// `base` maps the title image of `size` bytes and no title thread runs yet.
pub unsafe fn install(blake3_hex: &str, base: usize, size: usize) {
    if !enabled() {
        tracing::info!("glass scene fix: disabled (CLANCY_GLASS_SCENE_FIX=0)");
        return;
    }
    if !blake3_hex.to_ascii_lowercase().starts_with(BUILD_1_0_2_1)
        || DEFAULT_TEST_RVA + TITLE_CODE.len() > size
    {
        return;
    }
    // SAFETY: exact 8-byte instruction sequence verified by `patch` before writing; no title thread runs yet.
    match unsafe { crate::patch(base + DEFAULT_TEST_RVA, &TITLE_CODE, &KEEP_CODE) } {
        Ok(()) => tracing::info!(
            "glass scene fix: underwater glass keeps the title's quarter-size scene copy (CLANCY_GLASS_SCENE_FIX=0 disables)"
        ),
        Err(error) => tracing::warn!(%error, "glass scene fix: not patched"),
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::{KEEP_CODE, TITLE_CODE};
    use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READ, PAGE_READWRITE, VirtualAlloc, VirtualFree,
        VirtualProtect,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    struct TestFn(usize);

    impl TestFn {
        fn of(test: &[u8; 8]) -> Self {
            // push rsi; push rdi; mov esi, ecx; mov edi, edx; <test>; sete al; pop rdi; pop rsi; ret
            let mut code = vec![0x56, 0x57, 0x89, 0xCE, 0x89, 0xD7];
            code.extend_from_slice(test);
            code.extend_from_slice(&[0x0F, 0x94, 0xC0, 0x5F, 0x5E, 0xC3]);
            unsafe {
                let page = VirtualAlloc(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
                assert!(!page.is_null());
                std::ptr::copy_nonoverlapping(code.as_ptr(), page.cast::<u8>(), code.len());
                let mut old = 0u32;
                assert_ne!(VirtualProtect(page, 4096, PAGE_EXECUTE_READ, &mut old), 0);
                FlushInstructionCache(GetCurrentProcess(), page, code.len());
                Self(page as usize)
            }
        }

        fn defaulted(&self, flag: bool) -> Vec<u32> {
            let taken: extern "win64" fn(u32, u32) -> u8 = unsafe { std::mem::transmute(self.0) };
            (0..0x100)
                .filter(|&pass| taken(pass, 0xA5A5_A500 | u32::from(flag)) != 0)
                .collect()
        }
    }

    impl Drop for TestFn {
        fn drop(&mut self) {
            unsafe {
                VirtualFree(self.0 as *mut _, 0, MEM_RELEASE);
            }
        }
    }

    #[test]
    fn only_a_setup_that_asks_for_the_quarter_copy_keeps_it() {
        let (title, keep) = (TestFn::of(&TITLE_CODE), TestFn::of(&KEEP_CODE));
        assert_eq!(title.defaulted(false), [0x0B, 0x2B]);
        assert_eq!(title.defaulted(true), [0x0B, 0x2B]);
        assert_eq!(keep.defaulted(false), [0x0B, 0x2B]);
        assert_eq!(keep.defaulted(true), [0u32; 0]);
    }
}
