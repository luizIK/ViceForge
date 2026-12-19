//! Grows the title's `atMemoryPool` (global at `+0x8f237c8`, set at `+0xcc1385`)
//! from 20,000 to 80,000 48-byte entries (`CLANCY_AT_POOL_GROW`, on by default).
//!
//! When the lock-free free list runs dry after ~7+ minutes in busy scenes, the
//! title writes through a null pointer at `+0x4f3fc13` and crashes. Patching
//! the 9-byte pool size computation at `+0xcc83ec` lets the title allocate its
//! own GPU-readable backing storage 4x larger without changing any allocator
//! semantics.
//!
//! Adapted from PengVIn (GPL-3.0-or-later, `crates/pengvin-loader/src/at_pool.rs`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const BUILD_1_0_2_1: &str = "b99f876b74d4a77f";

const MADE_AT: usize = 0x00cc_1385;
const MADE_BYTES: [u8; 7] = [0x48, 0x89, 0x35, 0x3c, 0x24, 0x26, 0x08];
const GLOBAL: usize = 0x08f2_37c8;
/// 17-bit free-list index limit: no pool can exceed this.
const MOST: u32 = 0x1_ffff;
const EVERY: Duration = Duration::from_secs(60);

/// Four times the title's 20,000 entries; the pool maker takes at most 0x5fffff bytes.
const GROWN: u32 = 80_000;
const ENTRY: usize = 0x30;
const _: () = assert!(GROWN < MOST && GROWN as usize * ENTRY <= 0x5f_ffff);

/// `mov eax, [rax+0x18]; shl eax, 4; lea ebx, [rax+rax*2]` at `+0xcc83ec`.
const SIZED_AT: usize = 0x00cc_83ec;
const SIZED_OLD: [u8; 9] = [0x8b, 0x40, 0x18, 0xc1, 0xe0, 0x04, 0x8d, 0x1c, 0x40];

fn sized_code(bytes: u32) -> [u8; 9] {
    let b = bytes.to_le_bytes();
    [0xbb, b[0], b[1], b[2], b[3], 0x90, 0x90, 0x90, 0x90] // mov ebx, bytes; nop*4
}

fn enabled() -> bool {
    !std::env::var("CLANCY_AT_POOL_GROW").is_ok_and(|v| {
        matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no")
    })
}

#[repr(C)]
struct Pool {
    taken: *const u8,
    _owner: u64,
    _storage: u64,
    _head: u64,
    _entry: u32,
    count: u32,
}

/// # Safety
/// `pool` is null or a live `atMemoryPool` whose `taken` byte array stays mapped.
unsafe fn sample(pool: *const Pool) -> Option<(u32, u32)> {
    if pool.is_null() {
        return None;
    }
    // SAFETY: caller's contract.
    let (taken, count) = unsafe {
        (
            std::ptr::read_volatile(&(*pool).taken),
            std::ptr::read_volatile(&(*pool).count),
        )
    };
    if taken.is_null() || count == 0 || count > MOST {
        return None;
    }
    let used = (0..count as usize)
        .filter(|&i| unsafe { std::ptr::read_volatile(taken.add(i)) } & 1 != 0)
        .count() as u32;
    Some((used, count))
}

/// Stops and joins the background `atMemoryPool` monitor before the title image unmaps.
pub struct AtPoolGuard {
    stop: Arc<AtomicBool>,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl Drop for AtPoolGuard {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

/// Grows `atMemoryPool` to 80,000 entries and spawns a 60 s utilization monitor.
///
/// # Safety
/// `base` maps the title image of `size` bytes, no title thread runs yet, and the
/// returned guard must be dropped before `base` is unmapped.
pub unsafe fn install(blake3_hex: &str, base: usize, size: usize) -> Option<AtPoolGuard> {
    if !enabled() {
        tracing::info!("atMemoryPool: growth disabled (CLANCY_AT_POOL_GROW=0)");
        return None;
    }
    if !blake3_hex.to_ascii_lowercase().starts_with(BUILD_1_0_2_1) {
        return None;
    }
    if MADE_AT + MADE_BYTES.len() > size || SIZED_AT + SIZED_OLD.len() > size {
        return None;
    }
    // SAFETY: within mapped image bounds checked above.
    let made = unsafe { std::slice::from_raw_parts((base + MADE_AT) as *const u8, MADE_BYTES.len()) };
    if made != MADE_BYTES {
        tracing::warn!("atMemoryPool: unexpected bytes at title+{MADE_AT:#x}; keeping 20,000 entries");
        return None;
    }
    // SAFETY: bytes verified by `patch` before writing; no title thread runs yet.
    match unsafe { crate::patch(base + SIZED_AT, &SIZED_OLD, &sized_code((GROWN as usize * ENTRY) as u32)) } {
        Ok(()) => tracing::info!(entries = GROWN, "atMemoryPool: grown from 20,000 to {GROWN} entries (CLANCY_AT_POOL_GROW=0 disables)"),
        Err(error) => {
            tracing::warn!(%error, "atMemoryPool: could not grow; keeping 20,000 entries");
            return None;
        }
    }
    let stop = Arc::new(AtomicBool::new(false));
    let worker_stop = Arc::clone(&stop);
    let global = base + GLOBAL;
    let worker = std::thread::Builder::new()
        .name("viceforge-at-pool".into())
        .spawn(move || {
            let mut warned = 0u64;
            while !worker_stop.load(Ordering::Acquire) {
                std::thread::park_timeout(EVERY);
                if worker_stop.load(Ordering::Acquire) {
                    break;
                }
                // SAFETY: `global` stays mapped until `AtPoolGuard::drop` joins this thread.
                let pool = unsafe { std::ptr::read_volatile(global as *const *const Pool) };
                // SAFETY: live pool object belonging to the title.
                let Some((used, count)) = (unsafe { sample(pool) }) else {
                    continue;
                };
                let percent = u64::from(used) * 100 / u64::from(count);
                tracing::debug!(used, count, percent, "atMemoryPool: entries taken");
                if percent >= 90 && percent / 5 > warned {
                    warned = percent / 5;
                    tracing::warn!(
                        used,
                        count,
                        percent,
                        "atMemoryPool: nearly full; the title crashes if it runs out"
                    );
                }
            }
        });
    match worker {
        Ok(worker) => Some(AtPoolGuard { stop, worker: Some(worker) }),
        Err(error) => {
            tracing::warn!(%error, "atMemoryPool: monitor thread could not start");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_the_entries_marked_taken() {
        let taken = [1u8, 0, 1, 1, 0, 0];
        let pool = Pool {
            taken: taken.as_ptr(),
            _owner: 0,
            _storage: 0,
            _head: 0,
            _entry: 0x30,
            count: 6,
        };
        unsafe {
            assert_eq!(sample(&pool), Some((3, 6)));
            assert_eq!(sample(std::ptr::null()), None);
            let unmade = Pool { taken: std::ptr::null(), ..pool };
            assert_eq!(sample(&unmade), None);
        }
    }

    #[test]
    fn the_title_sizes_the_grown_pool() {
        assert_eq!(
            sized_code(3_840_000),
            [0xbb, 0x00, 0x98, 0x3a, 0x00, 0x90, 0x90, 0x90, 0x90]
        );
    }
}
