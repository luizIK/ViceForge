//! Overflow backing for the title's 18 MiB per-instance shader constant heap
//! (`title+0xf9f00`, `CLANCY_CONSTANT_HEAP_OVERFLOW`, on by default).
//!
//! When the lock-free 16-byte-unit bitmap runs dry in dense / narrow-FOV scenes,
//! the title returns the 16 bytes before the heap and traps at `+0x3e42d40` or
//! triggers multi-second freezes / TDR. This patch extends the graphics-regions
//! placeholder reservation (`+0x1e8645f`) by a configurable tail (32 MiB on <=10 GB
//! GPUs so D3D12's committed `fed_copy` stays lean on 8 GB cards; 64 MiB on >10 GB
//! GPUs; or `<MiB>` via `CLANCY_CONSTANT_HEAP_OVERFLOW`) and maps 4 MiB chunks
//! on demand through the title's own `XMem*` import thunks.
//!
//! Adapted from PengVIn (GPL-3.0-or-later, `crates/pengvin-loader/src/constant_heap.rs`).

use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, VirtualProtect};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

const BUILD_1_0_2_1: &str = "b99f876b74d4a77f";

struct Site {
    at: usize,
    what: &'static str,
    bytes: &'static [u8],
}

const NO_RUN: Site = Site {
    at: 0x000f_a018,
    what: "constant heap allocator finding no run",
    bytes: &[0x41, 0xb8, 0xff, 0xff, 0xff, 0xff, 0x45, 0x89, 0xfe],
};

const ALL_USED: Site = Site {
    at: 0x000f_9fe9,
    what: "constant heap allocator finding no free unit",
    bytes: &[0x41, 0xbe, 0xff, 0xff, 0xff, 0xff, 0xeb, 0x14],
};

/// `jmp +0x2d` from `ALL_USED` to `NO_RUN`, padded with 6 NOP bytes to match `ALL_USED.bytes.len()`.
const TO_NO_RUN: [u8; 8] = [0xeb, 0x2d, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90];

const GIVEN: Site = Site {
    at: 0x000f_a09a,
    what: "constant heap allocator handing a block out",
    bytes: &[0x48, 0x89, 0x01, 0x48, 0xc7, 0x41, 0x08, 0x00, 0x00, 0x00, 0x00],
};

const FREE: Site = Site {
    at: 0x04fb_0330,
    what: "constant heap free",
    bytes: &[0x4a, 0x8d, 0x44, 0x02, 0xff],
};

const VIRTUAL_ALLOC: Site = Site {
    at: 0x05f3_fcc0,
    what: "XMemVirtualAlloc import thunk",
    bytes: &[0xff, 0x25, 0x92, 0x3d, 0x85, 0x00],
};
const ALLOCATE_PAGES: Site = Site {
    at: 0x05f3_fcd0,
    what: "XMemAllocatePhysicalPages import thunk",
    bytes: &[0xff, 0x25, 0x3a, 0x3d, 0x85, 0x00],
};
const MAP_PAGES: Site = Site {
    at: 0x05f3_fce0,
    what: "XMemMapPhysicalPages import thunk",
    bytes: &[0xff, 0x25, 0x5a, 0x3d, 0x85, 0x00],
};

const RESERVE: Site = Site {
    at: 0x01e8_645f,
    what: "graphics regions reservation size",
    bytes: &[
        0x4b, 0x8d, 0x34, 0x08, 0x4d, 0x89, 0xcd, 0x4d, 0x89, 0xc4, 0x49, 0x89, 0xce, 0x48, 0x89, 0x55, 0x10, 0x48,
        0x01, 0xfe, 0x48, 0x03, 0xb5, 0x80, 0x00, 0x00, 0x00, 0x48, 0x83, 0xec, 0x30, 0x41, 0xb9, 0x07, 0x00, 0x00,
        0x00, 0x31, 0xc9, 0x48, 0x89, 0xf2, 0x41, 0xb8, 0x00, 0x20, 0x04, 0x00, 0xc7, 0x44, 0x24, 0x20, 0x01, 0x00,
        0x00, 0x00, 0x45, 0x31, 0xff,
    ],
};

fn reserve_code(tail: u32) -> Vec<u8> {
    let mut code = vec![0x4b, 0x8d, 0xb4, 0x08];
    code.extend(tail.to_le_bytes());
    code.extend(&RESERVE.bytes[4..27]);
    code.extend([
        0x48, 0x83, 0xec, 0x08, 0x6a, 0x01, 0x48, 0x83, 0xec, 0x20, 0x31, 0xc9, 0x44, 0x8d, 0x49, 0x07,
    ]);
    code.extend(&RESERVE.bytes[39..48]);
    code.extend(&RESERVE.bytes[56..]);
    code
}

const HEAP: usize = 0x0760_e158;
const CARD_BASE: usize = 0x075d_f140;
const LAST_ARENA: usize = 0x075d_f150;
const SIZES: [usize; 3] = [0x075d_f168, 0x075d_f170, 0x075d_f178];

const UNIT: usize = 16;
const CHUNK: usize = 4 << 20;
const PAGE: usize = 64 << 10;
const MIN_TAIL: usize = 16 << 20;
const MAX_TAIL: usize = 256 << 20;

const ARENA_KIND: u32 = 0x2040_6000;
const GRAPHICS_HEAP: u64 = 0x27;
const ARENA_PROTECTION: u32 = 0x2404;
const PAGE_FLAGS: u64 = 0x280;

#[derive(Debug)]
struct Chunk {
    at: usize,
    units: usize,
    free: Vec<u64>,
    next: usize,
}

impl Chunk {
    fn new(at: usize, bytes: usize) -> Self {
        let units = bytes / UNIT;
        let mut free = vec![u64::MAX; units.div_ceil(64)];
        if let (Some(last), rest @ 1..) = (free.last_mut(), units % 64) {
            *last = (1 << rest) - 1;
        }
        Self { at, units, free, next: 0 }
    }

    fn is_free(&self, unit: usize) -> bool {
        self.free[unit / 64] >> (unit % 64) & 1 != 0
    }

    fn run(&self, need: usize, from: usize, to: usize) -> Option<usize> {
        let (mut start, mut unit) = (from, from);
        while unit < to {
            if unit % 64 == 0 && unit == start && self.free[unit / 64] == 0 {
                unit += 64;
                start = unit;
            } else if self.is_free(unit) {
                unit += 1;
                if unit - start == need {
                    return Some(start);
                }
            } else {
                unit += 1;
                start = unit;
            }
        }
        None
    }

    fn give(&mut self, need: usize) -> Option<usize> {
        let first = self
            .run(need, self.next, self.units)
            .or_else(|| self.run(need, 0, self.units.min(self.next + need)))?;
        for unit in first..first + need {
            self.free[unit / 64] &= !(1 << (unit % 64));
        }
        self.next = first + need;
        Some(self.at + first * UNIT)
    }

    fn holds(&self, at: usize) -> bool {
        (self.at..self.at + self.units * UNIT).contains(&at)
    }

    fn take_back(&mut self, at: usize, units: usize) -> usize {
        let first = (at - self.at) / UNIT;
        let mut were_used = 0;
        for unit in first..(first + units).min(self.units) {
            were_used += usize::from(!self.is_free(unit));
            self.free[unit / 64] |= 1 << (unit % 64);
        }
        were_used
    }
}

#[derive(Debug, Default)]
struct Overflow {
    chunks: Vec<Chunk>,
    used: usize,
}

impl Overflow {
    fn give(&mut self, units: usize, more: impl FnOnce() -> Option<(usize, usize)>) -> Option<usize> {
        if units == 0 {
            return None;
        }
        let at = match self.chunks.iter_mut().rev().find_map(|chunk| chunk.give(units)) {
            Some(at) => at,
            None => {
                let (at, bytes) = more()?;
                let mut chunk = Chunk::new(at, bytes);
                let at = chunk.give(units)?;
                self.chunks.push(chunk);
                at
            }
        };
        self.used += units * UNIT;
        Some(at)
    }

    fn take_back(&mut self, at: usize, units: usize) -> bool {
        let Some(chunk) = self.chunks.iter_mut().find(|chunk| chunk.holds(at)) else {
            return false;
        };
        self.used -= chunk.take_back(at, units) * UNIT;
        true
    }

    fn held(&self) -> usize {
        self.chunks.iter().map(|chunk| chunk.units * UNIT).sum()
    }
}

static BASE: AtomicUsize = AtomicUsize::new(0);
static TAIL_BYTES: AtomicUsize = AtomicUsize::new(0);
static OVERFLOW: Mutex<Overflow> = Mutex::new(Overflow { chunks: Vec::new(), used: 0 });
static OVERFLOW_HELD: AtomicU64 = AtomicU64::new(0);
static OVERFLOW_USED: AtomicU64 = AtomicU64::new(0);
static OVERFLOW_MOST: AtomicU64 = AtomicU64::new(0);
static STRANGERS: AtomicU64 = AtomicU64::new(0);

fn overflow() -> std::sync::MutexGuard<'static, Overflow> {
    OVERFLOW.lock().unwrap_or_else(|e| e.into_inner())
}

fn count(overflow: &Overflow) {
    let used = overflow.used as u64;
    OVERFLOW_HELD.store(overflow.held() as u64, Ordering::Relaxed);
    OVERFLOW_USED.store(used, Ordering::Relaxed);
    OVERFLOW_MOST.fetch_max(used, Ordering::Relaxed);
}

fn in_reach(card_base: usize, at: usize, len: usize) -> bool {
    at >= card_base && at - card_base + len <= 1usize << 32
}

fn tail_start(card_base: usize, last_arena: usize, sizes: [usize; 3]) -> Option<usize> {
    let end = last_arena.checked_add(sizes[2])?;
    (card_base != 0 && card_base.checked_add(sizes.iter().sum())? == end && end.is_multiple_of(PAGE))
        .then_some(end)
}

fn chunk(base: usize, taken: usize) -> Option<(usize, usize)> {
    let word = |at: usize| unsafe { ((base + at) as *const usize).read_volatile() };
    let card_base = word(CARD_BASE);
    let Some(start) = tail_start(card_base, word(LAST_ARENA), SIZES.map(word)) else {
        tracing::error!("constant heap: graphics regions are not where the overflow tail was reserved");
        return None;
    };
    static TAIL_AT: AtomicUsize = AtomicUsize::new(0);
    if let Err(first) = TAIL_AT.compare_exchange(0, start, Ordering::AcqRel, Ordering::Acquire)
        && first != start
    {
        tracing::error!(
            first = format_args!("{first:#x}"),
            now = format_args!("{start:#x}"),
            "constant heap: graphics regions relocated"
        );
        return None;
    }
    let tail = TAIL_BYTES.load(Ordering::Acquire);
    let at = start + taken;
    if taken + CHUNK > tail || !in_reach(card_base, at, CHUNK) {
        tracing::error!(taken_mb = taken >> 20, tail_mb = tail >> 20, "constant heap: overflow tail spent");
        return None;
    }
    // SAFETY: validated import thunks for XMemVirtualAlloc, XMemAllocatePhysicalPages, XMemMapPhysicalPages.
    let (part, pages_for, map): (
        extern "win64" fn(*mut c_void, usize, u32, u64, u32) -> *mut c_void,
        extern "win64" fn(u64, *mut usize, *mut usize) -> i32,
        extern "win64" fn(*mut c_void, usize, *const usize) -> *mut c_void,
    ) = unsafe {
        (
            std::mem::transmute(base + VIRTUAL_ALLOC.at),
            std::mem::transmute(base + ALLOCATE_PAGES.at),
            std::mem::transmute(base + MAP_PAGES.at),
        )
    };
    if part(at as *mut c_void, CHUNK, ARENA_KIND, GRAPHICS_HEAP, ARENA_PROTECTION) as usize != at {
        tracing::error!(at = format_args!("{at:#x}"), "constant heap: overflow placeholder split refused");
        return None;
    }
    let mut pages = vec![0usize; CHUNK / PAGE];
    let mut given = pages.len();
    if pages_for(PAGE_FLAGS, &mut given, pages.as_mut_ptr()) == 0 || given != pages.len() {
        tracing::error!("constant heap: no physical pages for overflow chunk");
        return None;
    }
    if map(at as *mut c_void, pages.len(), pages.as_ptr()).is_null() {
        tracing::error!(at = format_args!("{at:#x}"), "constant heap: failed to map overflow chunk");
        return None;
    }
    Some((at, CHUNK))
}

extern "win64" fn give(units: u64) -> u64 {
    let base = BASE.load(Ordering::Acquire);
    let mut overflow = overflow();
    let chunks = overflow.chunks.len();
    let taken = overflow.held();
    let Some(at) = overflow.give(units as usize, || chunk(base, taken)) else {
        tracing::error!(
            units,
            held_mb = overflow.held() >> 20,
            "constant heap: heap full and overflow exhausted"
        );
        panic!("constant heap full and overflow exhausted for {units} units");
    };
    count(&overflow);
    if overflow.chunks.len() != chunks {
        tracing::info!(
            units,
            held_mb = overflow.held() >> 20,
            "constant heap: title heap full; grew overflow tail"
        );
    }
    at as u64
}

extern "win64" fn take_back(at: u64, bytes: u64) {
    let mut overflow = overflow();
    if overflow.take_back(at as usize, (bytes as usize).div_ceil(UNIT)) {
        count(&overflow);
    } else if STRANGERS.fetch_add(1, Ordering::Relaxed) == 0 {
        tracing::error!(
            at = format_args!("{at:#x}"),
            bytes,
            "constant heap: title freed block outside heap and overflow; ignored"
        );
    }
}

fn absolute_jump(to: usize) -> [u8; 14] {
    let mut code = [0u8; 14];
    code[0..6].copy_from_slice(&[0xff, 0x25, 0, 0, 0, 0]);
    code[6..14].copy_from_slice(&(to as u64).to_le_bytes());
    code
}

fn give_stub(give: usize, given: usize) -> Vec<u8> {
    let mut code = vec![0x51, 0x48, 0x83, 0xec, 0x28, 0x48, 0x89, 0xd1, 0x48, 0xb8];
    code.extend((give as u64).to_le_bytes());
    code.extend([0xff, 0xd0, 0x48, 0x83, 0xc4, 0x28, 0x59]);
    code.extend(absolute_jump(given));
    code
}

fn free_stub(heap: usize, take_back: usize, free_on: usize) -> Vec<u8> {
    let mut code = vec![0x49, 0xba];
    code.extend((heap as u64).to_le_bytes());
    code.extend([0x48, 0x89, 0xc8, 0x49, 0x2b, 0x02, 0x49, 0x3b, 0x42, 0x08]);
    let inside: Vec<u8> = FREE.bytes.iter().copied().chain(absolute_jump(free_on)).collect();
    code.extend([0x73, inside.len() as u8]);
    code.extend(inside);
    code.extend([0x48, 0x83, 0xec, 0x28, 0x48, 0xb8]);
    code.extend((take_back as u64).to_le_bytes());
    code.extend([0xff, 0xd0, 0x48, 0x83, 0xc4, 0x28, 0xc3]);
    code
}

/// Allocates an executable near page within 32-bit jump reach of `target`,
/// writes `stub` into it, and returns the 5-byte `jmp rel32` instruction.
unsafe fn emit_near_jump(target: usize, stub: &[u8]) -> Result<[u8; 5], String> {
    let page = crate::tls::near(target, 0).map_err(|e| format!("no near page: {e}"))? as usize;
    let rel = i32::try_from(page as i64 - (target + 5) as i64)
        .map_err(|_| "near page out of 32-bit jump reach".to_owned())?;
    unsafe {
        let mut old = 0u32;
        if VirtualProtect(page as *const _, 0x1000, PAGE_EXECUTE_READWRITE, &mut old) == 0 {
            return Err("VirtualProtect(RWX) failed on near stub page".into());
        }
        std::ptr::copy_nonoverlapping(stub.as_ptr(), page as *mut u8, stub.len());
        VirtualProtect(page as *const _, 0x1000, PAGE_EXECUTE_READ, &mut old);
        FlushInstructionCache(GetCurrentProcess(), page as *const _, stub.len());
    }
    let mut jmp = [0xE9u8; 5];
    jmp[1..5].copy_from_slice(&rel.to_le_bytes());
    Ok(jmp)
}

/// Tail size in bytes requested by `CLANCY_CONSTANT_HEAP_OVERFLOW` (`None` if disabled).
///
/// Disabled by default on D3D12 because extending the graphics-regions placeholder
/// with an unmapped tail causes `clancy_gpu::regions::in_graphics_heap` to reject
/// the graphics heap buffer and fall back from zero-copy `heapfeed` (`CLANCY_FED_MAPPED`)
/// to mirrored per-frame uploads and GPU readbacks. Opt-in only via an explicit
/// `CLANCY_CONSTANT_HEAP_OVERFLOW=1|<MiB>`.
fn requested_tail_bytes(env: Option<&str>, default_tail_mb: usize) -> Option<usize> {
    let default = (default_tail_mb << 20).clamp(MIN_TAIL, MAX_TAIL);
    let raw = env.map(str::trim).filter(|s| !s.is_empty())?;
    let lower = raw.to_ascii_lowercase();
    if matches!(lower.as_str(), "0" | "off" | "false" | "no" | "auto") {
        return None;
    }
    if matches!(lower.as_str(), "1" | "on" | "true" | "yes") {
        return Some(default);
    }
    if let Ok(mb) = lower.trim_end_matches("mb").trim_end_matches("mib").trim().parse::<usize>() {
        let bytes = (mb << 20).clamp(MIN_TAIL, MAX_TAIL);
        return Some((bytes / CHUNK) * CHUNK);
    }
    None
}

fn check_site(base: usize, size: usize, site: &Site) -> Result<(), String> {
    if site.at + site.bytes.len() > size {
        return Err(format!("{} at title+{:#x} outside image", site.what, site.at));
    }
    // SAFETY: validated within image bounds.
    let actual = unsafe { std::slice::from_raw_parts((base + site.at) as *const u8, site.bytes.len()) };
    if actual != site.bytes {
        return Err(format!("{} at title+{:#x}: unexpected bytes", site.what, site.at));
    }
    Ok(())
}

/// Installs the constant-heap overflow tail on retail build 1.0.2.1.
///
/// # Safety
/// `base` maps the title image of `size` bytes and no title thread runs yet.
pub unsafe fn install(blake3_hex: &str, base: usize, size: usize, default_tail_mb: usize) {
    if !blake3_hex.to_ascii_lowercase().starts_with(BUILD_1_0_2_1) {
        return;
    }
    let env = std::env::var("CLANCY_CONSTANT_HEAP_OVERFLOW").ok();
    let Some(tail) = requested_tail_bytes(env.as_deref(), default_tail_mb) else {
        tracing::debug!("constant heap: overflow off by default to preserve CLANCY_FED_MAPPED zero-copy heap");
        return;
    };
    for site in [&RESERVE, &NO_RUN, &ALL_USED, &GIVEN, &FREE, &VIRTUAL_ALLOC, &ALLOCATE_PAGES, &MAP_PAGES] {
        if let Err(why) = check_site(base, size, site) {
            tracing::warn!(%why, "constant heap: keeping title's 18 MiB constant heap");
            return;
        }
    }
    BASE.store(base, Ordering::Release);
    TAIL_BYTES.store(tail, Ordering::Release);

    let free_on = base + FREE.at + FREE.bytes.len();
    let to_free = match unsafe { emit_near_jump(base + FREE.at, &free_stub(base + HEAP, take_back as *const () as usize, free_on)) } {
        Ok(jmp) => jmp,
        Err(why) => {
            tracing::warn!(%why, "constant heap: could not emit free stub");
            return;
        }
    };
    let to_give = match unsafe { emit_near_jump(base + NO_RUN.at, &give_stub(give as *const () as usize, base + GIVEN.at)) } {
        Ok(jmp) => jmp,
        Err(why) => {
            tracing::warn!(%why, "constant heap: could not emit overflow stub");
            return;
        }
    };
    let mut no_run = to_give.to_vec();
    no_run.resize(NO_RUN.bytes.len(), 0x90);
    let reserve = reserve_code(tail as u32);

    // Patch order: reserve tail, then free handler, then allocator overflow sites.
    for (site, code) in [
        (&RESERVE, &reserve[..]),
        (&FREE, &to_free[..]),
        (&NO_RUN, &no_run[..]),
        (&ALL_USED, &TO_NO_RUN[..]),
    ] {
        // SAFETY: bytes verified above; no title thread runs yet.
        if let Err(error) = unsafe { crate::patch(base + site.at, site.bytes, code) } {
            tracing::warn!(%error, site = site.what, "constant heap: patch failed");
            return;
        }
    }
    tracing::info!(
        tail_mb = tail >> 20,
        "constant heap: on-demand overflow enabled (+{} MiB tail; CLANCY_CONSTANT_HEAP_OVERFLOW=0 disables)",
        tail >> 20
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHUNK_AT: usize = 0x1000_0000;

    #[test]
    fn overflow_allocates_and_frees_unit_by_unit() {
        let mut overflow = Overflow::default();
        let mut asked = 0;
        let mut more = || {
            asked += 1;
            Some((CHUNK_AT * asked, 4 * UNIT))
        };
        let a = overflow.give(2, &mut more).unwrap();
        let b = overflow.give(2, &mut more).unwrap();
        assert_eq!((a, b), (CHUNK_AT, CHUNK_AT + 2 * UNIT));
        assert_eq!(overflow.give(3, &mut more), Some(2 * CHUNK_AT));
        assert_eq!((overflow.held(), overflow.used), (8 * UNIT, 7 * UNIT));
        assert!(overflow.take_back(a + UNIT, 1));
        assert_eq!(overflow.used, 6 * UNIT);
        assert_eq!(overflow.give(1, &mut more), Some(2 * CHUNK_AT + 3 * UNIT));
        assert_eq!(overflow.give(1, &mut more), Some(a + UNIT));
        assert!(overflow.take_back(a, 4));
        assert_eq!(overflow.give(4, &mut more), Some(a));
        drop(more);
        assert_eq!(asked, 2);
    }

    #[test]
    fn reserve_code_matches_length_and_tail_encoding() {
        let code = reserve_code(32 << 20);
        assert_eq!(code.len(), RESERVE.bytes.len());
        assert_eq!(code[..8], [0x4b, 0x8d, 0xb4, 0x08, 0x00, 0x00, 0x00, 0x02]);
    }

    #[test]
    fn jumps_and_stubs_match_expected_targets() {
        assert_eq!(ALL_USED.at + 2 + TO_NO_RUN[1] as usize, NO_RUN.at);
        let stub = free_stub(0x1111, 0x2222, 0x3333);
        let branch = stub.iter().position(|&b| b == 0x73).unwrap();
        let inside = branch + 2;
        let outside = inside + stub[branch + 1] as usize;
        assert_eq!(stub[inside..inside + FREE.bytes.len()], *FREE.bytes);
        assert_eq!(stub[outside - 8..outside], 0x3333u64.to_le_bytes());
        assert_eq!(stub.last(), Some(&0xc3));
    }

    #[test]
    fn requested_tail_bytes_respects_env_and_defaults() {
        assert_eq!(requested_tail_bytes(None, 32), None);
        assert_eq!(requested_tail_bytes(None, 64), None);
        assert_eq!(requested_tail_bytes(Some("0"), 32), None);
        assert_eq!(requested_tail_bytes(Some("off"), 32), None);
        assert_eq!(requested_tail_bytes(Some("auto"), 32), None);
        assert_eq!(requested_tail_bytes(Some("1"), 32), Some(32 << 20));
        assert_eq!(requested_tail_bytes(Some("on"), 64), Some(64 << 20));
        assert_eq!(requested_tail_bytes(Some("128"), 32), Some(128 << 20));
        assert_eq!(requested_tail_bytes(Some("512"), 32), Some(256 << 20));
        assert_eq!(requested_tail_bytes(Some("8"), 32), Some(16 << 20));
    }
}
