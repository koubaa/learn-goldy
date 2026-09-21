//! Chapter 11 — Compute to surface (`bind_destination`, no render pipeline).

use goldy::{
    Buffer, BufferKind, DepositTarget, DepositTransaction, Instance, MemoryExchange, RequestAdapterOptions,
    RuntimeDescriptor, Scheme, SurfaceConfig, SurfaceExchange, Texture, Transaction,
};
use learn_goldy_common::{capture_readback, run_scene, CaptureDump, Scene};
use std::sync::Arc;
use std::time::Instant;
use winit::dpi::PhysicalSize;
use winit::window::Window;

#[goldy::gpu]
struct Uniforms {
    width: u32,
    height: u32,
    time: f32,
}

// ANCHOR: kernel
#[goldy::compute(workgroup_size = [8, 8, 1])]
fn plasma(uniforms: &[Uniforms], output: goldy::gpu::DirectSpatial<goldy::gpu::Float4>) {
    let tid = goldy::gpu::global_id();
    let u: Uniforms = uniforms[0];
    if tid.x >= u.width || tid.y >= u.height {
        return;
    }
    let uv = goldy::gpu::float2(tid.x as f32 / u.width as f32, tid.y as f32 / u.height as f32);
    let mut p = uv * 2.0 - 1.0;
    p.x *= u.width as f32 / u.height as f32;
    let mut v = 0.0;
    v += goldy::gpu::sin(p.x * 6.0 + u.time);
    v += goldy::gpu::sin(p.y * 6.0 + u.time * 1.3);
    v += goldy::gpu::sin((p.x + p.y) * 4.0 + u.time * 0.7);
    v += goldy::gpu::sin(goldy::gpu::length(p) * 8.0 - u.time * 2.0);
    v *= 0.25;
    let col = goldy::gpu::float3(
        0.5 + 0.5 * goldy::gpu::sin(v * 3.14159),
        0.5 + 0.5 * goldy::gpu::sin(v * 3.14159 + 2.094),
        0.5 + 0.5 * goldy::gpu::sin(v * 3.14159 + 4.188),
    );
    output[tid.xy] = goldy::gpu::float4(col.x, col.y, col.z, 1.0);
}
// ANCHOR_END: kernel

struct App {
    ctx: Option<goldy::Context>,
    kernel: Option<plasma::Kernel>,
    uniform: Option<Buffer>,
    surface: Option<SurfaceExchange>,
    present: Option<Transaction>,
    capture: Option<CaptureDump>,
    readback: Option<Texture>,
    scheme: Option<Scheme>,
    upload_scheme: Option<Scheme>,
    deposit: Option<DepositTransaction>,
    start: Instant,
    size: (u32, u32),
}

impl App {
    fn new() -> Self {
        Self {
            ctx: None,
            kernel: None,
            uniform: None,
            surface: None,
            present: None,
            capture: None,
            readback: None,
            scheme: None,
            upload_scheme: None,
            deposit: None,
            start: Instant::now(),
            size: (800, 600),
        }
    }

    // ANCHOR: record
    fn record_scheme(
        scheme: &mut Scheme,
        kernel: &plasma::Kernel,
        uniform: &Buffer,
        width: u32,
        height: u32,
        surface: Option<&SurfaceExchange>,
        readback: Option<&Texture>,
    ) -> anyhow::Result<Option<Transaction>> {
        if let Some(surface) = surface {
            let (lease, present) = surface.bind_destination(scheme)?;
            kernel.record(scheme, "compute", uniform, &lease).over_2d(width, height);
            Ok(Some(present))
        } else {
            let target = readback.expect("capture");
            kernel.record(scheme, "compute", uniform, target).over_2d(width, height);
            Ok(None)
        }
    }
    // ANCHOR_END: record
}

impl Scene for App {
    fn title() -> &'static str {
        "Learn Goldy — Compute to surface"
    }

    fn init(&mut self, window: Option<&Window>) -> anyhow::Result<()> {
        let instance = Instance::new()?;
        let device = Arc::new(
            instance
                .request_adapter(&RequestAdapterOptions::default())?
                .request_runtime(&RuntimeDescriptor::default())?,
        );
        let ctx = device.create_context()?;
        let kernel = plasma::Kernel::prepare(&device)?;
        let (surface, capture, readback, width, height) = if let Some(window) = window {
            let surface = SurfaceExchange::new(&ctx, window, SurfaceConfig::default())?;
            let (w, h) = surface.size();
            (Some(surface), None, None, w, h)
        } else {
            let capture = CaptureDump::from_env()?;
            let (w, h) = capture.size();
            let readback = capture_readback(&device, w, h)?;
            (None, Some(capture), Some(readback), w, h)
        };
        let uniform = device.acquire_buffer_with_data(
            &[Uniforms {
                width,
                height,
                time: 0.0,
            }],
            BufferKind::Scattered,
        )?;
        let mut scheme = Scheme::new(&ctx);
        let present = Self::record_scheme(
            &mut scheme,
            &kernel,
            &uniform,
            width,
            height,
            surface.as_ref(),
            readback.as_ref(),
        )?;
        let mut upload_scheme = Scheme::new(&ctx);
        let deposit = MemoryExchange::new(&ctx).bind_deposit(
            &mut upload_scheme,
            DepositTarget::buffer_elements::<Uniforms>(&uniform, 1),
        )?;
        self.size = (width, height);
        self.ctx = Some(ctx);
        self.kernel = Some(kernel);
        self.uniform = Some(uniform);
        self.surface = surface;
        self.present = present;
        self.capture = capture;
        self.readback = readback;
        self.scheme = Some(scheme);
        self.upload_scheme = Some(upload_scheme);
        self.deposit = Some(deposit);
        Ok(())
    }

    fn render(&mut self) -> anyhow::Result<()> {
        let (width, height) = self.size;
        let time = self
            .capture
            .as_ref()
            .map(CaptureDump::time)
            .unwrap_or_else(|| self.start.elapsed().as_secs_f32());
        self.deposit
            .as_ref()
            .unwrap()
            .write_data(0, &[Uniforms { width, height, time }])?;
        self.upload_scheme.as_mut().unwrap().submit()?;
        let mut submission = self.scheme.as_mut().unwrap().submit()?;
        learn_goldy_common::take_present_or_capture(
            &mut submission,
            self.present.as_ref(),
            self.readback.as_ref(),
            self.capture.as_mut(),
        )?;
        Ok(())
    }

    fn capture_done(&self) -> bool {
        self.capture.as_ref().is_none_or(CaptureDump::finished)
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width == 0 || size.height == 0 {
            return;
        }
        let Some(surface) = self.surface.as_mut() else {
            return;
        };
        let _ = surface.resize(size.width, size.height);
        let (width, height) = surface.size();
        self.size = (width, height);
        let (Some(ctx), Some(kernel), Some(uniform)) = (self.ctx.as_ref(), self.kernel.as_ref(), self.uniform.as_ref())
        else {
            return;
        };
        let mut scheme = Scheme::new(ctx);
        if let Ok(present) =
            Self::record_scheme(&mut scheme, kernel, uniform, width, height, self.surface.as_ref(), None)
        {
            self.present = present;
            self.scheme = Some(scheme);
        }
    }
}

fn main() -> anyhow::Result<()> {
    run_scene(App::new())
}
