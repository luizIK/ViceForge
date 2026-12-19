//! Clean load-time patch for the title's frame watchdog (`CLANCY_TITLE_WATCHDOG=0`).
//!
//! Disables both 30 s no-frame loops (`+0x2215c6e`, `+0x2215d82`), the 300 s GPU-section
//! heartbeat abort (`+0x2215bd8`), and the hang handler's null-store trap (`+0x23cf683`)
//! directly in mapped code before any thread starts — eliminating the legacy 500 ms
//! polling thread while also suppressing 300 s false aborts.
//!
//! Adapted from PengVIn (GPL-3.0-or-later, `crates/pengvin-loader/src/watchdog.rs`),
//! originally credited to `pengvin-linux-nvidia` (Kowalski & Sqaarf).

const BUILD_1_0_2_1: &str = "b99f876b74d4a77f";

struct Held {
    at: usize,
    what: &'static str,
    old: &'static [u8],
    new: &'static [u8],
}

const HELD: [Held; 4] = [
    Held {
        at: 0x0221_5c6e,
        what: "frame watchdog 30 s loop 1",
        old: &[0xff, 0xcd, 0x74, 0x04, 0x89, 0xeb],
        new: &[0xff, 0xcd, 0x66, 0x90, 0x89, 0xeb],
    },
    Held {
        at: 0x0221_5d82,
        what: "frame watchdog 30 s loop 2",
        old: &[0xff, 0xcd, 0x74, 0x04, 0x89, 0xe8],
        new: &[0xff, 0xcd, 0x66, 0x90, 0x89, 0xe8],
    },
    Held {
        at: 0x0221_5bd8,
        what: "frame watchdog 300 s heartbeat check",
        old: &[0xc5, 0x78, 0x2e, 0xc7, 0x73, 0x2e],
        new: &[0xc5, 0x78, 0x2e, 0xc7, 0x66, 0x90],
    },
    Held {
        at: 0x023c_f683,
        what: "hang handler store to address 0",
        old: &[0xc7, 0x04, 0x25, 0x00, 0x00, 0x00, 0x00, 0x21, 0xd4, 0x8b, 0x4d],
        new: &[0x66, 0x0f, 0x1f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00, 0x66, 0x90],
    },
];

/// Patches all four watchdog abort sites at load time on build 1.0.2.1.
/// Returns `true` if all four sites matched and were patched cleanly.
///
/// # Safety
/// `base` maps the title image of `size` bytes and no title thread runs yet.
pub unsafe fn hold(blake3_hex: &str, base: usize, size: usize) -> bool {
    if !blake3_hex.to_ascii_lowercase().starts_with(BUILD_1_0_2_1) {
        return false;
    }
    for h in &HELD {
        if h.at + h.old.len() > size {
            return false;
        }
        // SAFETY: validated within mapped image bounds.
        let actual = unsafe { std::slice::from_raw_parts((base + h.at) as *const u8, h.old.len()) };
        if actual != h.old {
            tracing::warn!(
                site = format_args!("{:#x}", h.at),
                what = h.what,
                "title watchdog: unexpected bytes; leaving watchdog untouched"
            );
            return false;
        }
    }
    for h in &HELD {
        // SAFETY: verified exact bytes above; no title thread runs yet.
        if let Err(error) = unsafe { crate::patch(base + h.at, h.old, h.new) } {
            tracing::warn!(%error, site = format_args!("{:#x}", h.at), what = h.what, "title watchdog: patch failed");
            return false;
        }
    }
    tracing::info!("title watchdog: held at load time (30 s loops, 300 s heartbeat & trap patched; CLANCY_TITLE_WATCHDOG=0)");
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_abort_jumps_and_trap_are_nopped() {
        for (h, jump, to) in [
            (&HELD[0], 2, 0x0221_5c76),
            (&HELD[1], 2, 0x0221_5d8a),
            (&HELD[2], 4, 0x0221_5c0c),
        ] {
            assert!(matches!(h.old[jump], 0x74 | 0x73));
            assert_eq!(h.at + jump + 2 + h.old[jump + 1] as usize, to);
            assert_eq!(&h.new[jump..jump + 2], &[0x66, 0x90]);
            assert_eq!((&h.new[..jump], &h.new[jump + 2..]), (&h.old[..jump], &h.old[jump + 2..]));
        }
        for h in &HELD {
            assert_eq!(h.new.len(), h.old.len(), "{}", h.what);
        }
    }
}
