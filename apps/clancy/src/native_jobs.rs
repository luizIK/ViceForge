//! Native x86-64 / AVX2+FMA+POPCNT replacements for four CPU-hot title routines
//! on build 1.0.2.1 (`CLANCY_NATIVE_JOBS`, on by default; `0`/`off` keeps the
//! title's originals):
//!
//! 1. `index_lookup` (`+0x4_7DC0`): linear-probing u32 table lookup.
//! 2. `sphere_select` (`+0x54C_03E0`, AVX2+FMA+POPCNT): 8-wide bounding sphere
//!    cull and LUT compaction.
//! 3. `recycle_buckets` (`+0x55A_E100`, AVX2): 16-slot SIMD empty-bucket scan.
//! 4. `release_dependencies` (`+0x4E5_3AD0`, AVX2): 7-bit bitplane dependency
//!    counter decrement across the job graph.
//!
//! Adapted from PengVIn (GPL-3.0-or-later, `apps/pengvin/src/title/native_jobs.rs`).

use std::arch::x86_64::*;

/// First 16 hex digits of Series X retail build 1.0.2.1's BLAKE3 hash.
const BUILD_1_0_2_1: &str = "b99f876b74d4a77f";

struct Job {
    name: &'static str,
    rva: usize,
    entry: &'static [u8],
}

const INDEX_LOOKUP: Job = Job {
    name: "index_lookup",
    rva: 0x004_7DC0,
    entry: &[0x56, 0x83, 0x79, 0x1C, 0x00],
};

const SPHERE_SELECT: Job = Job {
    name: "sphere_select",
    rva: 0x54C_03E0,
    entry: &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x48],
};

const RECYCLE_BUCKETS: Job = Job {
    name: "recycle_buckets",
    rva: 0x55A_E100,
    entry: &[0x56, 0x48, 0x8B, 0x81, 0x10, 0x00, 0x0F, 0x00],
};

const RELEASE_DEPENDENCIES: Job = Job {
    name: "release_dependencies",
    rva: 0x4E5_3AD0,
    entry: &[0x48, 0x0F, 0xBF, 0xC2, 0x48, 0xC7, 0xC2, 0xE0, 0xFD, 0xFF, 0xFF],
};

fn enabled() -> bool {
    !std::env::var("CLANCY_NATIVE_JOBS").is_ok_and(|v| {
        matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no")
    })
}

/// Replaces up to four hot title functions on build 1.0.2.1 with native
/// SIMD implementations (runtime-gated on AVX2/FMA/POPCNT so portable x86-64
/// binaries stay safe on every CPU).
///
/// # Safety
/// `base` is the mapped title image and no title thread runs yet.
pub unsafe fn install(blake3_hex: &str, base: usize) {
    if !enabled() {
        tracing::info!("native jobs: disabled (CLANCY_NATIVE_JOBS=0)");
        return;
    }
    if !blake3_hex.to_ascii_lowercase().starts_with(BUILD_1_0_2_1) {
        return;
    }
    let mut installed = Vec::with_capacity(4);
    let mut place = |job: &Job, with: usize| {
        // SAFETY: exact build hash checked above, `clancy_loader::replace` verifies the
        // exact entry bytes before patching, and no title thread runs yet.
        match unsafe { clancy_loader::replace(base + job.rva, job.entry, with) } {
            Ok(()) => installed.push(job.name),
            Err(error) => tracing::warn!(
                %error,
                job = job.name,
                rva = format_args!("{:#x}", job.rva),
                "native jobs: keeping title's original routine"
            ),
        }
    };

    place(&INDEX_LOOKUP, lookup as *const () as usize);

    if is_x86_feature_detected!("avx2") {
        if is_x86_feature_detected!("fma") && is_x86_feature_detected!("popcnt") {
            place(&SPHERE_SELECT, select as *const () as usize);
        }
        place(&RECYCLE_BUCKETS, recycle as *const () as usize);
        place(&RELEASE_DEPENDENCIES, release_dependencies as *const () as usize);
    }

    if !installed.is_empty() {
        tracing::info!(
            jobs = %installed.join(", "),
            count = installed.len(),
            "native jobs: installed AVX2/FMA replacements (CLANCY_NATIVE_JOBS=0 disables)"
        );
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Spheres {
    count: i32,
    x: *const f32,
    y: *const f32,
    z: *const f32,
    radius_squared: *const f32,
}

#[repr(align(64))]
struct Lookup([[u8; 8]; 256]);

static PACK: Lookup = {
    let mut rows = [[0; 8]; 256];
    let mut mask = 0usize;
    while mask < 256 {
        let mut bits = mask;
        let mut row = [mask.trailing_ones() as u8; 8];
        let mut i = 0;
        while bits != 0 {
            row[i] = bits.trailing_zeros() as u8;
            bits &= bits - 1;
            i += 1;
        }
        rows[mask] = row;
        mask += 1;
    }
    Lookup(rows)
};

#[target_feature(enable = "avx2,fma,popcnt")]
unsafe extern "win64" fn select(
    indices: *mut u32,
    distances: *mut f32,
    written: u32,
    spheres: *const Spheres,
    first: u32,
    end: u32,
    center: *const f32,
) -> u32 {
    match end.checked_sub(first) {
        None | Some(0) => written,
        Some(1) => unsafe { compact::<1>(indices, distances, written, spheres, first, end, center) },
        Some(2) => unsafe { select_batches::<2>(indices, distances, written, spheres, first, end, center) },
        _ => unsafe { select_batches::<0>(indices, distances, written, spheres, first, end, center) },
    }
}

#[inline(never)]
#[target_feature(enable = "avx2,fma,popcnt")]
unsafe extern "win64" fn select_batches<const N: u32>(
    indices: *mut u32,
    distances: *mut f32,
    written: u32,
    spheres: *const Spheres,
    first: u32,
    end: u32,
    center: *const f32,
) -> u32 {
    unsafe { compact::<N>(indices, distances, written, spheres, first, end, center) }
}

#[inline(always)]
unsafe fn compact<const N: u32>(
    indices: *mut u32,
    distances: *mut f32,
    mut written: u32,
    spheres: *const Spheres,
    first: u32,
    end: u32,
    center: *const f32,
) -> u32 {
    unsafe {
        let spheres = *spheres;
        let count = _mm256_set1_epi32(spheres.count);
        let x = _mm256_set1_ps(*center);
        let y = _mm256_set1_ps(*center.add(1));
        let z = _mm256_set1_ps(*center.add(2));
        let lanes = _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7);
        let mut ids = _mm256_or_si256(_mm256_set1_epi32((first << 3) as i32), lanes);
        let blocks = if N == 0 { end - first } else { N };
        for i in 0..blocks {
            let block = first + i;
            let start = block as usize * 8;
            let dx = _mm256_sub_ps(_mm256_loadu_ps(spheres.x.add(start)), x);
            let dy = _mm256_sub_ps(_mm256_loadu_ps(spheres.y.add(start)), y);
            let dz = _mm256_sub_ps(_mm256_loadu_ps(spheres.z.add(start)), z);
            let xy = _mm256_fmadd_ps(dy, dy, _mm256_mul_ps(dx, dx));
            let d2 = _mm256_fmadd_ps(dz, dz, xy);
            let radius = _mm256_loadu_ps(spheres.radius_squared.add(start));
            let inside = _mm256_cmp_ps::<_CMP_LE_OS>(d2, radius);
            let valid = _mm256_and_ps(inside, _mm256_castsi256_ps(_mm256_cmpgt_epi32(count, ids)));
            let mask = _mm256_movemask_ps(valid) as u8;
            if mask != 0 {
                let order = _mm256_cvtepu8_epi32(_mm_loadl_epi64(
                    PACK.0[usize::from(mask)].as_ptr().cast(),
                ));
                let positions = _mm256_and_si256(ids, _mm256_castps_si256(valid));
                let values = _mm256_and_ps(d2, valid);
                _mm256_storeu_si256(
                    indices.add(written as usize).cast(),
                    _mm256_permutevar8x32_epi32(positions, order),
                );
                _mm256_storeu_ps(
                    distances.add(written as usize),
                    _mm256_permutevar8x32_ps(values, order),
                );
                written = written.wrapping_add(mask.count_ones());
            }
            ids = _mm256_add_epi32(ids, _mm256_set1_epi32(8));
        }
    }
    written
}

#[repr(C)]
struct Buckets {
    slots: *mut *mut Node,
    capacity: u32,
    _reserved: u32,
    count: u32,
    _storage: [u8; 20],
    free: *mut Node,
}

#[repr(C)]
struct Node {
    free_next: *mut Node,
    _payload: [u8; 24],
    next: *mut Node,
}

const _: () = {
    assert!(std::mem::offset_of!(Buckets, count) == 0x10);
    assert!(std::mem::offset_of!(Buckets, free) == 0x28);
    assert!(std::mem::offset_of!(Node, next) == 0x20);
};

#[target_feature(enable = "avx2")]
unsafe extern "win64" fn recycle(owner: *mut u8) -> *mut Buckets {
    unsafe {
        let table = owner.add(0xf0010).cast::<*mut Buckets>().read();
        let capacity = (*table).capacity as usize;
        let mut left = (*table).count;
        if left != 0 && capacity != 0 {
            let slots = (*table).slots;
            let mut head = (*table).free;
            let mut i = 0;
            while left != 0 && capacity - i >= 16 {
                let mut used = 0u32;
                for j in (0..16).step_by(4) {
                    let row = _mm256_loadu_si256(slots.add(i + j).cast());
                    let empty = _mm256_cmpeq_epi64(row, _mm256_setzero_si256());
                    used |= (!(_mm256_movemask_pd(_mm256_castsi256_pd(empty)) as u32) & 15) << j;
                }
                while used != 0 && left != 0 {
                    let at = i + used.trailing_zeros() as usize;
                    used &= used - 1;
                    release_chain(slots.add(at), &mut head, &mut left);
                }
                i += 16;
            }
            while left != 0 && i < capacity {
                if !slots.add(i).read().is_null() {
                    release_chain(slots.add(i), &mut head, &mut left);
                }
                i += 1;
            }
            (*table).free = head;
        }
        (*table).count = 0;
        owner.add(0xf001c).cast::<u32>().write(0x3000);
        table
    }
}

#[inline(always)]
unsafe fn release_chain(slot: *mut *mut Node, head: &mut *mut Node, left: &mut u32) {
    unsafe {
        let mut node = slot.read();
        while !node.is_null() {
            let next = (*node).next;
            (*node).free_next = *head;
            *head = node;
            *left = left.wrapping_sub(1);
            node = next;
        }
        slot.write(std::ptr::null_mut());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Pair {
    key: u32,
    value: u32,
}

#[repr(C)]
struct Indices {
    _header: [u8; 24],
    capacity: u32,
    entries: u32,
    slots: *const Pair,
    single: *const u8,
    _rest: [u8; 60],
    count: u16,
}

const _: () = {
    assert!(std::mem::offset_of!(Indices, slots) == 0x20);
    assert!(std::mem::offset_of!(Indices, single) == 0x28);
    assert!(std::mem::offset_of!(Indices, count) == 0x6c);
};

unsafe extern "win64" fn lookup(map: *const Indices, key: u32, result: *mut u32) -> bool {
    unsafe {
        if (*map).entries == 0 {
            let count = (*map).count as u32;
            if key < count {
                result.write_unaligned(key);
                return true;
            }
            if count == 1 && (*map).single.add(0x1c).cast::<u32>().read() == key {
                result.write_unaligned(0);
                return true;
            }
            return false;
        }
        let capacity = (*map).capacity;
        if key == u32::MAX || capacity == 0 {
            return false;
        }
        let mask = capacity - 1;
        let mut index = key & mask;
        let slots = (*map).slots;
        loop {
            let pair = slots.add(index as usize);
            let found = (*pair).key;
            if found == key {
                result.write_unaligned((*pair).value);
                return true;
            }
            if found == u32::MAX {
                return false;
            }
            index = (index + 1) & mask;
        }
    }
}

#[target_feature(enable = "avx2")]
unsafe extern "win64" fn release_dependencies(graph: *mut u8, job: i16) {
    const STRIDE: usize = 0x220;
    unsafe {
        let rows = graph.add(0x1aa0).cast::<*const u8>().read();
        let row = rows.add(job as u32 as usize * STRIDE);
        let counts = graph.add(0x310);
        let update = |offset: usize, half: bool| {
            let load = |p: *const u8| {
                if half {
                    _mm256_zextsi128_si256(_mm_loadu_si128(p.cast()))
                } else {
                    _mm256_loadu_si256(p.cast())
                }
            };
            let store = |p: *mut u8, value| {
                if half {
                    _mm_storeu_si128(p.cast(), _mm256_castsi256_si128(value));
                } else {
                    _mm256_storeu_si256(p.cast(), value);
                }
            };
            let mut borrow = load(row.add(offset));
            let mut pending = _mm256_setzero_si256();
            for bit in 0..7 {
                let plane = counts.add(bit * STRIDE + offset);
                let old = load(plane);
                let next = _mm256_xor_si256(old, borrow);
                borrow = _mm256_andnot_si256(old, borrow);
                pending = _mm256_or_si256(pending, next);
                store(plane, next);
            }
            store(counts.add(7 * STRIDE + offset), pending);
        };
        let head = counts.addr() & 16;
        if head != 0 {
            update(0, true);
        }
        for offset in (head..STRIDE - head).step_by(32) {
            update(offset, false);
        }
        if head != 0 {
            update(STRIDE - 16, true);
        }
        graph.add(0x1850).write(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_lookup_handles_linear_probe_and_direct_modes() {
        let slots = [
            Pair { key: 8, value: 80 },
            Pair { key: 1, value: 10 },
            Pair { key: 9, value: 90 },
            Pair { key: u32::MAX, value: 0 },
            Pair { key: u32::MAX, value: 0 },
            Pair { key: u32::MAX, value: 0 },
            Pair { key: u32::MAX, value: 0 },
            Pair { key: u32::MAX, value: 0 },
        ];
        let map = Indices {
            _header: [0; 24],
            capacity: 8,
            entries: 3,
            slots: slots.as_ptr(),
            single: std::ptr::null(),
            _rest: [0; 60],
            count: 0,
        };
        let mut out = 0u32;
        unsafe {
            assert!(lookup(&map, 9, &mut out));
            assert_eq!(out, 90);
            assert!(lookup(&map, 8, &mut out));
            assert_eq!(out, 80);
            assert!(!lookup(&map, 17, &mut out));
            assert!(!lookup(&map, u32::MAX, &mut out));
        }

        // Direct mode (entries == 0).
        let mut single_obj = [0u8; 0x20];
        single_obj[0x1c..0x20].copy_from_slice(&0x1234u32.to_le_bytes());
        let direct = Indices {
            _header: [0; 24],
            capacity: 0,
            entries: 0,
            slots: std::ptr::null(),
            single: single_obj.as_ptr(),
            _rest: [0; 60],
            count: 1,
        };
        unsafe {
            assert!(lookup(&direct, 0, &mut out));
            assert_eq!(out, 0);
            assert!(lookup(&direct, 0x1234, &mut out));
            assert_eq!(out, 0);
            assert!(!lookup(&direct, 0x9999, &mut out));
        }
    }

    #[test]
    fn sphere_select_compacts_hits_within_radius_and_count() {
        if !(is_x86_feature_detected!("avx2")
            && is_x86_feature_detected!("fma")
            && is_x86_feature_detected!("popcnt"))
        {
            return;
        }
        let x = [0.0f32, 10.0, 1.0, 20.0, 0.0, 3.0, 0.0, 0.0, 0.5, 50.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let y = [0.0f32; 16];
        let z = [0.0f32; 16];
        let r2 = [4.0f32; 16];
        let spheres = Spheres {
            count: 10, // Only indices 0..10 are valid
            x: x.as_ptr(),
            y: y.as_ptr(),
            z: z.as_ptr(),
            radius_squared: r2.as_ptr(),
        };
        let center = [0.0f32, 0.0, 0.0];
        let mut out_idx = [0u32; 24];
        let mut out_dist = [0.0f32; 24];
        let written = unsafe {
            select(
                out_idx.as_mut_ptr(),
                out_dist.as_mut_ptr(),
                0,
                &spheres,
                0,
                2,
                center.as_ptr(),
            )
        };
        // Hits in 0..10 with d^2 <= 4.0: 0 (0), 2 (1), 4 (0), 6 (0), 7 (0), 8 (0.25).
        assert_eq!(written, 6);
        assert_eq!(&out_idx[..6], &[0, 2, 4, 6, 7, 8]);
        assert!((out_dist[1] - 1.0).abs() < 1e-5);
        assert!((out_dist[5] - 0.25).abs() < 1e-5);
    }

    #[test]
    fn recycle_buckets_returns_all_chained_nodes_to_freelist() {
        if !is_x86_feature_detected!("avx2") {
            return;
        }
        let mut n1 = Node { free_next: std::ptr::null_mut(), _payload: [0; 24], next: std::ptr::null_mut() };
        let mut n2 = Node { free_next: std::ptr::null_mut(), _payload: [0; 24], next: &raw mut n1 };
        let mut n3 = Node { free_next: std::ptr::null_mut(), _payload: [0; 24], next: std::ptr::null_mut() };
        let mut slots = [std::ptr::null_mut::<Node>(); 20];
        slots[3] = &raw mut n2;
        slots[18] = &raw mut n3;
        let mut buckets = Buckets {
            slots: slots.as_mut_ptr(),
            capacity: 20,
            _reserved: 0,
            count: 3,
            _storage: [0; 20],
            free: std::ptr::null_mut(),
        };
        let mut owner = vec![0u8; 0xf0024];
        unsafe {
            owner.as_mut_ptr().add(0xf0010).cast::<*mut Buckets>().write(&raw mut buckets);
            let ret = recycle(owner.as_mut_ptr());
            assert_eq!(ret, &raw mut buckets);
            assert_eq!(buckets.count, 0);
            assert_eq!(owner.as_ptr().add(0xf001c).cast::<u32>().read(), 0x3000);
        }
        assert!(slots.iter().all(|p| p.is_null()));
        let mut freed = 0usize;
        let mut cur = buckets.free;
        while !cur.is_null() {
            freed += 1;
            cur = unsafe { (*cur).free_next };
        }
        assert_eq!(freed, 3);
    }

    #[test]
    fn release_dependencies_decrements_bitplane_counters_and_updates_pending() {
        if !is_x86_feature_detected!("avx2") {
            return;
        }
        const STRIDE: usize = 0x220;
        let mut graph = vec![0u8; 0x1b00];
        let mut rows = vec![0u8; STRIDE * 2];
        // Job 1 releases bit 0 (counter 2 -> 1) and bit 1 (counter 1 -> 0) at byte 0.
        rows[STRIDE] = 0b0000_0011;
        // Initial counts at byte 0: bit 0 has value 2 (plane 1 = 1), bit 1 has value 1 (plane 0 = 1).
        graph[0x310] = 0b0000_0010; // plane 0
        graph[0x310 + STRIDE] = 0b0000_0001; // plane 1
        unsafe {
            graph.as_mut_ptr().add(0x1aa0).cast::<*const u8>().write(rows.as_ptr());
            release_dependencies(graph.as_mut_ptr(), 1);
        }
        // After decrement: bit 0 -> 1 (plane0=1, plane1=0), bit 1 -> 0 (plane0=0, plane1=0).
        assert_eq!(graph[0x310], 0b0000_0001);
        assert_eq!(graph[0x310 + STRIDE], 0b0000_0000);
        // Plane 7 holds pending OR mask: only bit 0 still non-zero.
        assert_eq!(graph[0x310 + 7 * STRIDE], 0b0000_0001);
        assert_eq!(graph[0x1850], 1);
    }
}
