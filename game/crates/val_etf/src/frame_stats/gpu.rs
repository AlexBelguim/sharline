//! The GPU's time per frame for the overlay's '+ CPU/GPU' level ([`super`]): two timestamps around the whole render
//! graph, resolved and read back a few frames later.
//!
//! Needs the adapter's `TIMESTAMP_QUERY` and `TIMESTAMP_QUERY_INSIDE_ENCODERS` (DX12 and Vulkan on desktop GPUs; Bevy
//! asks for every feature the adapter has). Without them the overlay says so and the verdict falls back on the render
//! thread's wait for a swapchain image. Off, the systems return at once; the query set and buffers are made on first
//! use and dropped again once the switch is off and nothing is in flight.

use super::StatsShared;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::render_resource::{
    Buffer, BufferDescriptor, BufferUsages, CommandEncoderDescriptor, MapMode, WgpuFeatures,
};
use bevy::render::renderer::{PendingCommandBuffers, RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

/// Frames in flight the timer can track (the GPU runs a frame or two behind; a frame without a free slot is not
/// timed).
const SLOTS: u32 = 4;
/// Each slot's two timestamps resolve at a multiple of this in the resolve buffer.
const STRIDE: u64 = wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT;

pub struct GpuTimerPlugin;

impl Plugin for GpuTimerPlugin {
    fn build(&self, app: &mut App) {
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else { return };
        render_app.init_resource::<GpuTimer>().add_systems(
            RenderGraph,
            (
                begin.in_set(RenderGraphSystems::Begin),
                end.after(RenderGraphSystems::Render).before(RenderGraphSystems::Submit),
                map.in_set(RenderGraphSystems::Finish),
            ),
        );
    }
}

/// The features GPU timing needs.
pub fn timing_features() -> WgpuFeatures {
    WgpuFeatures::TIMESTAMP_QUERY | WgpuFeatures::TIMESTAMP_QUERY_INSIDE_ENCODERS
}

#[derive(Resource, Default)]
struct GpuTimer {
    gpu: Option<Gpu>,
    /// The slot this frame writes, between `begin` and `map`.
    current: Option<usize>,
}

struct Gpu {
    queries: wgpu::QuerySet,
    resolve: Buffer,
    slots: Vec<Slot>,
    /// Nanoseconds per timestamp tick.
    period_ns: f64,
}

struct Slot {
    readback: Buffer,
    /// Its frame's timestamps are on their way back.
    in_flight: bool,
    /// The readback's map: [`WAITING`], [`MAPPED`] or [`FAILED`].
    mapped: Arc<AtomicU8>,
}

const WAITING: u8 = 0;
const MAPPED: u8 = 1;
const FAILED: u8 = 2;

impl Gpu {
    fn new(device: &RenderDevice, queue: &RenderQueue) -> Self {
        let queries = device.wgpu_device().create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("frame_stats_gpu_timer"),
            ty: wgpu::QueryType::Timestamp,
            count: SLOTS * 2,
        });
        let resolve = device.create_buffer(&BufferDescriptor {
            label: Some("frame_stats_gpu_resolve"),
            size: STRIDE * SLOTS as u64,
            usage: BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let slots = (0..SLOTS)
            .map(|_| Slot {
                readback: device.create_buffer(&BufferDescriptor {
                    label: Some("frame_stats_gpu_readback"),
                    size: 16,
                    usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }),
                in_flight: false,
                mapped: Arc::new(AtomicU8::new(WAITING)),
            })
            .collect();
        Gpu { queries, resolve, slots, period_ns: queue.get_timestamp_period() as f64 }
    }

    /// Read back every slot whose frame has arrived: its GPU time (ms) goes to `out` when `report`.
    fn collect(&mut self, report: bool, mut out: impl FnMut(f64)) {
        for slot in &mut self.slots {
            let state = slot.mapped.load(Ordering::Acquire);
            if !slot.in_flight || state == WAITING {
                continue;
            }
            slot.mapped.store(WAITING, Ordering::Release);
            slot.in_flight = false;
            if state == FAILED {
                continue;
            }
            {
                let data = slot.readback.slice(..).get_mapped_range();
                let t = |i: usize| u64::from_le_bytes(data[i * 8..i * 8 + 8].try_into().unwrap_or_default());
                if let Some(ms) = gpu_ms(t(0), t(1), self.period_ns)
                    && report
                {
                    out(ms);
                }
            }
            slot.readback.unmap();
        }
    }
}

/// A frame's GPU time (ms) from its two timestamps, `None` for a pair that cannot be one frame (out of order, or
/// longer than a second: a reset or a missing write).
pub fn gpu_ms(start: u64, end: u64, period_ns: f64) -> Option<f64> {
    let ms = end.checked_sub(start)? as f64 * period_ns / 1.0e6;
    (start != 0 && ms > 0.0 && ms < 1000.0).then_some(ms)
}

fn begin(
    mut timer: ResMut<GpuTimer>,
    shared: Res<StatsShared>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    mut pending: ResMut<PendingCommandBuffers>,
) {
    let on = shared.on();
    if !on {
        // Let what is in flight land, then drop the query set and buffers.
        if let Some(gpu) = &mut timer.gpu {
            gpu.collect(false, |_| {});
            if gpu.slots.iter().all(|s| !s.in_flight) {
                timer.gpu = None;
            }
        }
        return;
    }
    if !device.features().contains(timing_features()) {
        shared.render().gpu_unsupported = true;
        return;
    }
    let gpu = timer.gpu.get_or_insert_with(|| Gpu::new(&device, &queue));
    gpu.collect(true, |ms| {
        let mut sums = shared.render();
        sums.gpu_frames += 1;
        sums.gpu_ms += ms;
    });
    let Some(i) = gpu.slots.iter().position(|s| !s.in_flight) else { return };
    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor { label: Some("frame_stats_gpu_begin") });
    encoder.write_timestamp(&gpu.queries, i as u32 * 2);
    pending.push([encoder.finish()]);
    gpu.slots[i].in_flight = true;
    timer.current = Some(i);
}

fn end(timer: Res<GpuTimer>, device: Res<RenderDevice>, mut pending: ResMut<PendingCommandBuffers>) {
    let (Some(i), Some(gpu)) = (timer.current, &timer.gpu) else { return };
    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor { label: Some("frame_stats_gpu_end") });
    let first = i as u32 * 2;
    encoder.write_timestamp(&gpu.queries, first + 1);
    encoder.resolve_query_set(&gpu.queries, first..first + 2, &gpu.resolve, STRIDE * i as u64);
    encoder.copy_buffer_to_buffer(&gpu.resolve, STRIDE * i as u64, &gpu.slots[i].readback, 0, 16);
    pending.push([encoder.finish()]);
}

/// After the submit: ask for the slot's readback (it maps once the GPU has run the frame).
fn map(mut timer: ResMut<GpuTimer>) {
    let Some(i) = timer.current.take() else { return };
    let Some(gpu) = &timer.gpu else { return };
    let slot = &gpu.slots[i];
    let flag = slot.mapped.clone();
    slot.readback.slice(..).map_async(MapMode::Read, move |result| {
        flag.store(if result.is_ok() { MAPPED } else { FAILED }, Ordering::Release);
    });
}
