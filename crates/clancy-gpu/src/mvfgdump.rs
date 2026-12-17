//! Captures of what MVFG frame generation ([`crate::mvfg`]) is given and what it makes, to tune its rules away from
//! the game: with `CLANCY_MVFG_DUMP=<folder>`, F8 in the game's window (or a file named `agora` put in the folder)
//! saves the next `CLANCY_MVFG_DUMP_FRAMES` title frames (24 when unset) into `<folder>/burst-<nnn>/`. For each:
//! the picture MVFG moves (`-b.png`, without the interface where there is one), the picture shown (`-hud.png`, when
//! the two differ), its depth (`-depth.zz`) and motion vectors (`-mv.zz`) as their rows of texels, zlib-compressed,
//! the frames MVFG made between it and the one before (`-gen<k>.png`, with the interface put back), and what MVFG
//! was told (`.json`). The copies are read back and written by a thread of their own once the card is past them;
//! the title slows while a burst is taken.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

use crate::host::transition;

/// The folder bursts go to, if capturing (made if it is not there).
fn folder() -> Option<&'static PathBuf> {
    static FOLDER: OnceLock<Option<PathBuf>> = OnceLock::new();
    FOLDER
        .get_or_init(|| {
            let folder = std::env::var_os("CLANCY_MVFG_DUMP").filter(|v| !v.is_empty()).map(PathBuf::from)?;
            match std::fs::create_dir_all(&folder) {
                Ok(()) => tracing::info!(
                    path = %folder.display(),
                    frames = frames(),
                    "MVFG capture: on; F8 in the game (or a file named agora in the folder) takes a burst"
                ),
                Err(e) => tracing::warn!(error = %e, path = %folder.display(), "MVFG capture: the folder could not be made"),
            }
            Some(folder)
        })
        .as_ref()
}

/// The title frames a burst takes: `CLANCY_MVFG_DUMP_FRAMES`, 3 to 240; 24 when unset or not a number.
fn frames() -> u32 {
    static FRAMES: OnceLock<u32> = OnceLock::new();
    *FRAMES.get_or_init(|| {
        std::env::var("CLANCY_MVFG_DUMP_FRAMES")
            .ok()
            .and_then(|v| v.trim().parse::<u32>().ok())
            .filter(|&n| n >= 3)
            .unwrap_or(24)
            .min(240)
    })
}

/// The burst being taken.
struct Burst {
    dir: PathBuf,
    number: u32,
    next: u32,
    started: Instant,
}

static BURST: Mutex<Option<Burst>> = Mutex::new(None);

/// Whether a burst was asked for since the last call: F8 went down while the game's window had the focus (read at
/// most every 40 ms), or the folder holds a file named `agora` (looked for every second; removed).
fn asked(folder: &Path) -> bool {
    static START: OnceLock<Instant> = OnceLock::new();
    static LAST_KEY: AtomicU64 = AtomicU64::new(0);
    static LAST_FILE: AtomicU64 = AtomicU64::new(0);
    static DOWN: AtomicBool = AtomicBool::new(false);
    let now = START.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1;
    let mut asked = false;
    if now.saturating_sub(LAST_KEY.load(Relaxed)) >= 40 {
        LAST_KEY.store(now, Relaxed);
        use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
        let mut pid = 0u32;
        // SAFETY: plain queries of the foreground window and the key's state.
        let down = unsafe {
            let window = GetForegroundWindow();
            !window.is_invalid()
                && GetWindowThreadProcessId(window, Some(&mut pid)) != 0
                && pid == std::process::id()
                && GetAsyncKeyState(0x77) as u16 & 0x8000 != 0
        };
        if down {
            asked = !DOWN.swap(true, Relaxed);
        } else {
            DOWN.store(false, Relaxed);
        }
    }
    if now.saturating_sub(LAST_FILE.load(Relaxed)) >= 1000 {
        LAST_FILE.store(now, Relaxed);
        let file = folder.join("agora");
        if file.exists() {
            if let Err(e) = std::fs::remove_file(&file) {
                tracing::warn!(error = %e, "MVFG capture: the file agora could not be removed");
            }
            asked = true;
        }
    }
    asked
}

/// A new burst, in the first `burst-<nnn>` folder not there.
fn start(folder: &Path) -> Option<Burst> {
    let number = (0..1000u32).find(|n| !folder.join(format!("burst-{n:03}")).exists())?;
    let dir = folder.join(format!("burst-{number:03}"));
    if let Err(e) = std::fs::create_dir_all(&dir) {
        tracing::warn!(error = %e, path = %dir.display(), "MVFG capture: the burst's folder could not be made");
        return None;
    }
    tracing::info!(burst = number, frames = frames(), path = %dir.display(), "MVFG capture: taking a burst");
    Some(Burst { dir, number, next: 0, started: Instant::now() })
}

/// One texture's copy into a buffer the processor reads.
struct Read {
    /// The file's name, without the folder.
    file: String,
    buffer: ID3D12Resource,
    footprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
    rows: u32,
    row_bytes: u64,
    /// Whether it is written as a PNG (8-bit colour), and whether its bytes are blue first.
    png: bool,
    bgra: bool,
}

/// What a frame of a burst read back, to be written once the card has run the list that copies it.
pub(crate) struct Pending {
    dir: PathBuf,
    stem: String,
    reads: Vec<Read>,
    meta: String,
    /// The burst's number when this is its last frame.
    last: Option<u32>,
}

// SAFETY: D3D12 objects are free-threaded; the buffers are only read once the card is past their copies.
unsafe impl Send for Pending {}

/// 8-bit colour formats, and whether blue comes first.
fn colour8(format: DXGI_FORMAT) -> Option<bool> {
    match format {
        DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB | DXGI_FORMAT_R8G8B8A8_TYPELESS => Some(false),
        DXGI_FORMAT_B8G8R8A8_UNORM | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB | DXGI_FORMAT_B8G8R8A8_TYPELESS => Some(true),
        _ => None,
    }
}

/// Records on `list` a copy of `texture`'s first subresource into a readback buffer: the texture taken from `state`
/// to a copy's source and back.
fn read(
    device: &ID3D12Device,
    list: &ID3D12GraphicsCommandList,
    texture: &ID3D12Resource,
    state: D3D12_RESOURCE_STATES,
    name: String,
) -> Option<(Read, String)> {
    let mut footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
    let mut rows = 0u32;
    let mut row_bytes = 0u64;
    let mut total = 0u64;
    // SAFETY: a live texture; outputs for one subresource.
    let desc = unsafe { texture.GetDesc() };
    // SAFETY: as above.
    unsafe {
        device.GetCopyableFootprints(
            &desc,
            0,
            1,
            0,
            Some(&mut footprint),
            Some(&mut rows),
            Some(&mut row_bytes),
            Some(&mut total),
        );
    }
    if total == 0 || total == u64::MAX || rows == 0 {
        return None;
    }
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
    let buffer_desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: total,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let mut buffer: Option<ID3D12Resource> = None;
    // SAFETY: plain creation of a buffer.
    let made = unsafe {
        device.CreateCommittedResource(
            &heap,
            D3D12_HEAP_FLAG_NONE,
            &buffer_desc,
            D3D12_RESOURCE_STATE_COPY_DEST,
            None,
            &mut buffer,
        )
    };
    if let Err(e) = made {
        tracing::warn!(error = %e, "MVFG capture: no readback buffer");
        return None;
    }
    let buffer = buffer?;
    crate::hostmem::committed(crate::hostmem::Pool::Diagnostics, &heap, &buffer);
    // SAFETY: an open list; locations naming live resources (the caller keeps the texture until the list has run;
    // the buffer is kept by the read); the texture is in `state` here and left in it.
    unsafe {
        if state != D3D12_RESOURCE_STATE_COPY_SOURCE {
            list.ResourceBarrier(&[transition(texture, state, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
        }
        let to = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::transmute_copy(&buffer),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: footprint },
        };
        let from = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::transmute_copy(texture),
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
        };
        list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
        if state != D3D12_RESOURCE_STATE_COPY_SOURCE {
            list.ResourceBarrier(&[transition(texture, D3D12_RESOURCE_STATE_COPY_SOURCE, state)]);
        }
    }
    let colour = colour8(desc.Format);
    let file = format!("{name}.{}", if colour.is_some() { "png" } else { "zz" });
    let meta = format!(
        "{{\"file\":\"{file}\",\"format\":{},\"width\":{},\"height\":{},\"rows\":{rows},\"row_bytes\":{row_bytes}}}",
        desc.Format.0, desc.Width, desc.Height
    );
    Some((
        Read { file, buffer, footprint, rows, row_bytes, png: colour.is_some(), bgra: colour.unwrap_or(false) },
        meta,
    ))
}

/// A number for the JSON: finite ones as they are, others as a string ("inf").
fn num(v: f32) -> String {
    if v.is_finite() { format!("{v}") } else { format!("\"{v}\"") }
}

/// Records on `list` the copies of a frame of the burst being taken, if one is (a burst begins when asked for,
/// [`asked`]): `f` as MVFG was given it, its outputs already made (and the interface put back), `shown` the
/// picture presented (with the interface). Every texture is in the state [`crate::mvfg::Frame`] names and is
/// left in it; the caller keeps them until the list has run, and gives what this returns to [`sent`] once it has
/// sent the list.
pub(crate) fn record(
    list: &ID3D12GraphicsCommandList,
    f: &crate::mvfg::Frame,
    shown: &ID3D12Resource,
) -> Option<Pending> {
    let folder = folder()?;
    let mut burst = BURST.lock().unwrap_or_else(|e| e.into_inner());
    if asked(folder) && burst.is_none() {
        *burst = start(folder);
    }
    let (dir, number, index, ms) = {
        let b = burst.as_mut()?;
        let at = (b.dir.clone(), b.number, b.next, b.started.elapsed().as_secs_f64() * 1000.0);
        b.next += 1;
        at
    };
    let last = index + 1 >= frames();
    if last {
        *burst = None;
    }
    drop(burst);
    let host = crate::host::host()?;
    let device = &host.device;
    let stem = format!("frame-{index:04}");
    let srv = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
    let bare = f.picture.as_raw() != shown.as_raw();
    let count = f.outputs.len().min(crate::mvfg::MOST as usize);
    let mut reads = Vec::with_capacity(4 + count);
    let mut files = Vec::with_capacity(4 + count);
    let mut take = |made: Option<(Read, String)>, role: &str| {
        if let Some((r, meta)) = made {
            files.push(format!("\"{role}\":{meta}"));
            reads.push(r);
        }
    };
    take(read(device, list, f.picture, srv, format!("{stem}-b")), "b");
    if bare {
        take(read(device, list, shown, srv, format!("{stem}-hud")), "hud");
    }
    take(read(device, list, f.depth, srv, format!("{stem}-depth")), "depth");
    take(read(device, list, f.vectors, srv, format!("{stem}-mv")), "mv");
    for (k, output) in f.outputs.iter().take(count).enumerate() {
        let role = format!("gen{}", k + 1);
        take(
            read(device, list, output, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, format!("{stem}-{role}")),
            &role,
        );
    }
    let ts: Vec<String> = (1..=count).map(|k| num(k as f32 / (count + 1) as f32)).collect();
    let meta = format!(
        "{{\"burst\":{number},\"index\":{index},\"title_frame\":{},\"ms\":{ms:.3},\"size\":[{},{}],\"format\":{},\
         \"render\":[{},{}],\"vectors_scale\":[{},{}],\"planes\":[{},{}],\"depth_inverted\":{},\"reset\":{},\
         \"bare\":{bare},\"count\":{count},\"t\":[{}],\"off\":{},\"files\":{{{}}}}}",
        crate::frame::current(),
        f.size[0],
        f.size[1],
        f.format.0,
        f.render[0],
        f.render[1],
        num(f.vectors_scale[0]),
        num(f.vectors_scale[1]),
        num(f.planes[0]),
        num(f.planes[1]),
        f.depth_inverted,
        f.reset,
        ts.join(","),
        crate::mvfg::switches(),
        files.join(",")
    );
    if last {
        tracing::info!(burst = number, frames = index + 1, "MVFG capture: burst taken; being written");
    }
    Some(Pending { dir, stem, reads, meta, last: last.then_some(number) })
}

/// A frame of a burst ([`record`]) whose list was sent, to signal `fence` with `value` when it has run: written by
/// the capture's thread once the fence has that value.
pub(crate) fn sent(pending: Pending, fence: &ID3D12Fence, value: u64) {
    static WRITER: OnceLock<Mutex<mpsc::Sender<Job>>> = OnceLock::new();
    let writer = WRITER.get_or_init(|| {
        let (to, from) = mpsc::channel::<Job>();
        let spawned = std::thread::Builder::new().name("mvfg-dump".into()).spawn(move || {
            for job in from {
                write(job);
            }
        });
        if let Err(e) = spawned {
            tracing::warn!(error = %e, "MVFG capture: no thread to write it");
        }
        Mutex::new(to)
    });
    let job = Job { pending, fence: fence.clone(), value };
    if writer.lock().unwrap_or_else(|e| e.into_inner()).send(job).is_err() {
        tracing::warn!("MVFG capture: a frame not written (no writer)");
    }
}

struct Job {
    pending: Pending,
    fence: ID3D12Fence,
    value: u64,
}

// SAFETY: as [`Pending`]; fences are free-threaded.
unsafe impl Send for Job {}

/// Waits for the card to be past the job's copies, then writes its files.
fn write(job: Job) {
    let waited = Instant::now();
    // SAFETY: a live fence.
    while unsafe { job.fence.GetCompletedValue() } < job.value {
        if waited.elapsed() > Duration::from_secs(20) {
            tracing::warn!(frame = %job.pending.stem, "MVFG capture: the card did not reach the copies; frame skipped");
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let p = &job.pending;
    for r in &p.reads {
        let pitch = r.footprint.Footprint.RowPitch as usize;
        let row = r.row_bytes as usize;
        let rows = r.rows as usize;
        let mut tight = Vec::with_capacity(row * rows);
        let mut data = std::ptr::null_mut();
        // SAFETY: the card is past the copy (the fence has the value signalled behind its list); the mapping spans
        // the footprint's rows, read before it is unmapped.
        unsafe {
            if r.buffer.Map(0, None, Some(&mut data)).is_err() || data.is_null() {
                tracing::warn!(file = %r.file, "MVFG capture: a copy could not be read");
                continue;
            }
            let base = data.cast::<u8>().add(r.footprint.Offset as usize);
            for y in 0..rows {
                tight.extend_from_slice(std::slice::from_raw_parts(base.add(y * pitch), row));
            }
            r.buffer.Unmap(0, None);
        }
        let bytes = if r.png {
            png_rgb(r.footprint.Footprint.Width, rows as u32, &tight, r.bgra)
        } else {
            zlib(&tight, 1)
        };
        if let Err(e) = std::fs::write(p.dir.join(&r.file), bytes) {
            tracing::warn!(error = %e, file = %r.file, "MVFG capture: a file could not be written");
        }
    }
    if let Err(e) = std::fs::write(p.dir.join(format!("{}.json", p.stem)), &p.meta) {
        tracing::warn!(error = %e, frame = %p.stem, "MVFG capture: its description could not be written");
    }
    if let Some(burst) = p.last {
        tracing::info!(burst, path = %p.dir.display(), "MVFG capture: burst written");
    }
}

/// `raw` zlib-compressed at `level`; empty if that failed.
fn zlib(raw: &[u8], level: i32) -> Vec<u8> {
    let mut out = vec![0u8; zlib_rs::compress_bound(raw.len())];
    let made = {
        let (made, rc) = zlib_rs::compress_slice(&mut out, raw, zlib_rs::DeflateConfig::new(level));
        if rc != zlib_rs::ReturnCode::Ok {
            return Vec::new();
        }
        made.len()
    };
    out.truncate(made);
    out
}

/// A PNG of 8-bit RGB from `width` x `rows` RGBA (or BGRA) texels, rows tightly packed; each row filtered by its
/// left neighbour (PNG filter 1), for a smaller file at a fast level.
fn png_rgb(width: u32, rows: u32, rgba: &[u8], bgra: bool) -> Vec<u8> {
    let w = width as usize;
    let mut raw = Vec::with_capacity((w * 3 + 1) * rows as usize);
    for line in rgba.chunks_exact(w * 4).take(rows as usize) {
        raw.push(1);
        let mut before = [0u8; 3];
        for p in line.chunks_exact(4) {
            let px = if bgra { [p[2], p[1], p[0]] } else { [p[0], p[1], p[2]] };
            raw.extend([
                px[0].wrapping_sub(before[0]),
                px[1].wrapping_sub(before[1]),
                px[2].wrapping_sub(before[2]),
            ]);
            before = px;
        }
    }
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::with_capacity(13);
    header.extend(width.to_be_bytes());
    header.extend(rows.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]);
    chunk(&mut png, b"IHDR", &header);
    chunk(&mut png, b"IDAT", &zlib(&raw, 2));
    chunk(&mut png, b"IEND", &[]);
    png
}

fn chunk(png: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    png.extend((data.len() as u32).to_be_bytes());
    let start = png.len();
    png.extend(kind);
    png.extend(data);
    let crc = crc32(&png[start..]);
    png.extend(crc.to_be_bytes());
}

fn crc32(bytes: &[u8]) -> u32 {
    static TABLE: OnceLock<[u32; 256]> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut t = [0u32; 256];
        for (n, e) in t.iter_mut().enumerate() {
            let mut c = n as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
            }
            *e = c;
        }
        t
    });
    let mut crc = !0u32;
    for &b in bytes {
        crc = table[((crc ^ u32::from(b)) & 0xff) as usize] ^ (crc >> 8);
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_and_zlib_round_trip_in_form() {
        // A 2x2 picture: the PNG has its signature and three chunks; the zlib stream is not empty.
        let rgba = [255u8, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 9, 9, 9, 255];
        let png = png_rgb(2, 2, &rgba, false);
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[12..16], b"IHDR");
        assert!(png.ends_with(&crc32(b"IEND").to_be_bytes()));
        assert!(!zlib(&[1, 2, 3, 4], 1).is_empty());
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn numbers_for_json() {
        assert_eq!(num(0.5), "0.5");
        assert_eq!(num(f32::INFINITY), "\"inf\"");
    }
}
