//! A measurement, not a test of behaviour: what a command-list boundary costs
//! the card. The title records some 258 lists a frame (9 submissions), and the
//! card-time sums put ~36 us "between lists" at each boundary; those sums take
//! timestamps at every boundary, so they may cost the gap themselves. This runs
//! the same copies on the hardware queue with no timestamps, as N lists of one
//! copy each in one `ExecuteCommandLists`, against one list of N copies, and
//! times each by its fence, the median of several rounds.
//!
//! `cargo test -p clancy-gpu --release list_boundary -- --ignored --nocapture`

use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::core::Interface;

fn buffer(device: &ID3D12Device, bytes: u64) -> ID3D12Resource {
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: bytes,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let mut out: Option<ID3D12Resource> = None;
    // SAFETY: plain committed buffer creation.
    unsafe {
        device
            .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut out)
            .unwrap();
    }
    out.unwrap()
}

struct Rig {
    device: ID3D12Device,
    queue: ID3D12CommandQueue,
    fence: ID3D12Fence,
    value: u64,
}

impl Rig {
    fn new() -> Self {
        // SAFETY: the default adapter; a direct queue and a fence.
        unsafe {
            let mut device: Option<ID3D12Device> = None;
            D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device).unwrap();
            let device = device.unwrap();
            let queue: ID3D12CommandQueue = device
                .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() })
                .unwrap();
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            Self { device, queue, fence, value: 0 }
        }
    }

    /// `lists` lists, recorded by `record`, run in one submission: the time
    /// from the submission to the fence after it.
    fn run(&mut self, lists: &[ID3D12GraphicsCommandList]) -> Duration {
        let raw: Vec<Option<ID3D12CommandList>> = lists.iter().map(|l| Some(l.cast().unwrap())).collect();
        self.value += 1;
        // SAFETY: closed lists of this device; the event waits for the fence.
        unsafe {
            let event = CreateEventW(None, false, false, None).unwrap();
            let began = Instant::now();
            self.queue.ExecuteCommandLists(&raw);
            self.queue.Signal(&self.fence, self.value).unwrap();
            self.fence.SetEventOnCompletion(self.value, event).unwrap();
            assert_eq!(WaitForSingleObject(event, 10_000), WAIT_OBJECT_0);
            let took = began.elapsed();
            let _ = CloseHandle(event);
            took
        }
    }
}

fn median(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

#[test]
#[ignore = "a measurement on the hardware D3D12 adapter"]
fn list_boundary_cost_on_the_hardware_queue() {
    let mut rig = Rig::new();
    const N: usize = 258;
    const ROUNDS: usize = 15;
    let src = buffer(&rig.device, 64 << 20);
    let dst = buffer(&rig.device, 64 << 20);
    let copy_bytes: u64 = 64 << 10;
    // SAFETY: allocators and lists of this device; copies inside both buffers.
    let make = |device: &ID3D12Device, copies: usize, empty: bool| -> (ID3D12CommandAllocator, ID3D12GraphicsCommandList) {
        unsafe {
            let alloc: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
            let list: ID3D12GraphicsCommandList =
                device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &alloc, None).unwrap();
            if !empty {
                for i in 0..copies {
                    let off = (i as u64 * copy_bytes) % ((64 << 20) - copy_bytes);
                    list.CopyBufferRegion(&dst, off, &src, off, copy_bytes);
                }
            }
            list.Close().unwrap();
            (alloc, list)
        }
    };
    for (label, empty) in [("copies of 64 KiB", false), ("empty lists", true)] {
        let many: Vec<_> = (0..N).map(|_| make(&rig.device, 1, empty)).collect();
        let many_lists: Vec<_> = many.iter().map(|(_, l)| l.clone()).collect();
        let one = make(&rig.device, N, empty);
        // Warm both once.
        rig.run(&many_lists);
        rig.run(std::slice::from_ref(&one.1));
        let mut t_many = Vec::new();
        let mut t_one = Vec::new();
        for _ in 0..ROUNDS {
            t_many.push(rig.run(&many_lists));
            t_one.push(rig.run(std::slice::from_ref(&one.1)));
        }
        let (m, o) = (median(t_many), median(t_one));
        let per = (m.as_secs_f64() - o.as_secs_f64()) / (N - 1) as f64 * 1e6;
        eprintln!(
            "{label}: {N} lists of one {:.3} ms, one list of {N} {:.3} ms; a boundary costs {per:.1} us",
            m.as_secs_f64() * 1e3,
            o.as_secs_f64() * 1e3,
        );
    }
}
