//! Chapter 15 — Leases and the transient pool.

use goldy::{
    BufferFlags, BufferKind, Color, Instance, RequestAdapterOptions, RuntimeDescriptor, Scheme, SurfaceConfig,
    SurfaceExchange, TargetLoad, Texture, Transaction,
};
use learn_goldy_common::{capture_readback, run_scene, CaptureDump, Scene};
use std::sync::Arc;
use winit::dpi::PhysicalSize;
use winit::window::Window;

struct App {
    ctx: Option<goldy::Context>,
    surface: Option<SurfaceExchange>,
    present: Option<Transaction>,
    capture: Option<CaptureDump>,
    readback: Option<Texture>,
    scheme: Option<Scheme>,
}

impl App {
    fn new() -> Self {
        Self {
            ctx: None,
            surface: None,
            present: None,
            capture: None,
            readback: None,
            scheme: None,
        }
    }
}

impl Scene for App {
    fn title() -> &'static str {
        "Learn Goldy — Warehouse"
    }

    fn init(&mut self, window: Option<&Window>) -> anyhow::Result<()> {
        let instance = Instance::new()?;
        let device = Arc::new(
            instance
                .request_adapter(&RequestAdapterOptions::default())?
                .request_runtime(&RuntimeDescriptor::default())?,
        );
        let ctx = device.create_context()?;
        let (surface, capture, readback, format, width, height) = if let Some(window) = window {
            let surface = SurfaceExchange::new(&ctx, window, SurfaceConfig::default())?;
            let format = surface.format();
            let (w, h) = surface.size();
            (Some(surface), None, None, format, w, h)
        } else {
            let capture = CaptureDump::from_env()?;
            let (w, h) = capture.size();
            let readback = capture_readback(&device, w, h)?;
            (None, Some(capture), Some(readback), CaptureDump::format(), w, h)
        };

        // ANCHOR: lease
        let scene_rt = ctx.lease_render_target(width.max(1), height.max(1), format, None)?;
        let scratch = ctx.acquire_transient_buffer(256, BufferKind::Scattered, BufferFlags::GPU_ONLY, Some(4))?;
        // ANCHOR_END: lease

        let mut scheme = Scheme::new(&ctx);
        let pass = scheme.render_pass(
            "clear",
            &scene_rt,
            TargetLoad::Clear(Color {
                r: 0.12,
                g: 0.28,
                b: 0.22,
                a: 1.0,
            }),
        );
        pass.finish();
        let present;

        if let Some(surface) = surface.as_ref() {
            present = Some(surface.bind_render_target(&mut scheme, &scene_rt)?);
        } else {
            let readback = readback.as_ref().unwrap();
            scheme.copy_to_texture(&scene_rt, readback)?;
            present = None;
            /* host read after submit */
        }

        ctx.return_transient_buffer(scratch);

        self.ctx = Some(ctx);
        self.surface = surface;
        self.present = present;
        self.capture = capture;
        self.readback = readback;
        self.scheme = Some(scheme);
        Ok(())
    }

    fn render(&mut self) -> anyhow::Result<()> {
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
        let _ = size;
    }
}

fn main() -> anyhow::Result<()> {
    run_scene(App::new())
}
