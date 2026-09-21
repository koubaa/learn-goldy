//! Chapter 13 — FrameOrchestrator paces CPU/GPU depth around a retained scheme.

use goldy::{
    Color, FrameOrchestrator, Instance, Lease, LeaseRenderTarget, RequestAdapterOptions, RuntimeDescriptor, Scheme,
    SurfaceConfig, SurfaceExchange, TargetLoad, Texture, Transaction,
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
    scene_rt: Option<Lease<LeaseRenderTarget>>,
    scheme: Option<Scheme>,
    orch: Option<FrameOrchestrator>,
}

impl App {
    fn new() -> Self {
        Self {
            ctx: None,
            surface: None,
            present: None,
            capture: None,
            readback: None,
            scene_rt: None,
            scheme: None,
            orch: None,
        }
    }

    fn record_scheme(
        scheme: &mut Scheme,
        scene_rt: &Lease<LeaseRenderTarget>,
        surface: Option<&SurfaceExchange>,
        readback: Option<&Texture>,
    ) -> anyhow::Result<Option<Transaction>> {
        let pass = scheme.render_pass(
            "clear",
            scene_rt,
            TargetLoad::Clear(Color {
                r: 0.2,
                g: 0.15,
                b: 0.4,
                a: 1.0,
            }),
        );
        pass.finish();
        if let Some(surface) = surface {
            Ok(Some(surface.bind_render_target(scheme, scene_rt)?))
        } else {
            scheme.copy_to_texture(scene_rt, readback.expect("capture"))?;
            Ok(None)
        }
    }
}

impl Scene for App {
    fn title() -> &'static str {
        "Learn Goldy — Pipelined frames"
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
        let mut scheme = Scheme::new(&ctx);
        let scene_rt = ctx.lease_render_target(width.max(1), height.max(1), format, None)?;
        let present = Self::record_scheme(&mut scheme, &scene_rt, surface.as_ref(), readback.as_ref())?;
        // ANCHOR: orch
        let orch = FrameOrchestrator::new(&ctx, 3);
        // ANCHOR_END: orch
        self.ctx = Some(ctx);
        self.surface = surface;
        self.present = present;
        self.capture = capture;
        self.readback = readback;
        self.scene_rt = Some(scene_rt);
        self.scheme = Some(scheme);
        self.orch = Some(orch);
        Ok(())
    }

    fn render(&mut self) -> anyhow::Result<()> {
        let orch = self.orch.as_mut().unwrap();
        // ANCHOR: frame
        let handle = orch.begin_frame()?;
        let mut submission = self.scheme.as_mut().unwrap().submit()?;
        if let Some(present) = &self.present {
            (&mut submission >> present).take()?;
            orch.end_frame_for_present(handle, &submission)?;
            orch.note_presented(&submission);
        } else {
            let readback = self.readback.as_ref().unwrap();
            let pixels = (&mut submission >> &**readback).take_bytes()?;
            self.capture.as_mut().unwrap().write_rgba(&pixels)?;
            orch.end_frame_standalone(handle, &submission)?;
        }
        // ANCHOR_END: frame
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
        let format = surface.format();
        let (width, height) = surface.size();
        let Some(ctx) = self.ctx.as_ref() else {
            return;
        };
        let mut scheme = Scheme::new(ctx);
        if let Ok(rt) = ctx.lease_render_target(width.max(1), height.max(1), format, None) {
            if let Ok(present) = Self::record_scheme(&mut scheme, &rt, self.surface.as_ref(), None) {
                self.present = present;
                self.scheme = Some(scheme);
                self.scene_rt = Some(rt);
            }
        }
    }
}

fn main() -> anyhow::Result<()> {
    run_scene(App::new())
}
