//! Chapter 2 — The scheme and the surface.
//!
//! A retained scheme that clears an offscreen target and presents it.

use goldy::{
    Color, Instance, Lease, LeaseRenderTarget, RequestAdapterOptions, RuntimeDescriptor, Scheme, SurfaceConfig,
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
    scene_rt: Option<Lease<LeaseRenderTarget>>,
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
            scene_rt: None,
            scheme: None,
        }
    }

    // ANCHOR: record
    fn record_scheme(
        scheme: &mut Scheme,
        scene_rt: &Lease<LeaseRenderTarget>,
        surface: Option<&SurfaceExchange>,
        readback: Option<&Texture>,
    ) -> anyhow::Result<Option<Transaction>> {
        let bg = Color {
            r: 0.15,
            g: 0.35,
            b: 0.55,
            a: 1.0,
        };
        let pass = scheme.render_pass("clear", scene_rt, TargetLoad::Clear(bg));
        pass.finish();

        if let Some(surface) = surface {
            let present = surface.bind_render_target(scheme, scene_rt)?;
            Ok(Some(present))
        } else {
            scheme.copy_to_texture(scene_rt, readback.expect("capture"))?;
            Ok(None)
        }
    }
    // ANCHOR_END: record
}

impl Scene for App {
    fn title() -> &'static str {
        "Learn Goldy — Scheme and surface"
    }

    fn init(&mut self, window: Option<&Window>) -> anyhow::Result<()> {
        // ANCHOR: init
        let instance = Instance::new()?;
        let device = Arc::new(
            instance
                .request_adapter(&RequestAdapterOptions::default())?
                .request_runtime(&RuntimeDescriptor::default())?,
        );
        let ctx = device.create_context()?;
        // ANCHOR_END: init

        let (surface, capture, readback, format, width, height) = if let Some(window) = window {
            let surface = SurfaceExchange::new(&ctx, window, SurfaceConfig::default())?;
            let format = surface.format();
            let (width, height) = surface.size();
            (Some(surface), None, None, format, width, height)
        } else {
            let capture = CaptureDump::from_env()?;
            let (width, height) = capture.size();
            let readback = capture_readback(&device, width, height)?;
            (
                None,
                Some(capture),
                Some(readback),
                CaptureDump::format(),
                width,
                height,
            )
        };

        let mut scheme = Scheme::new(&ctx);
        let scene_rt = ctx.lease_render_target(width.max(1), height.max(1), format, None)?;
        let present = Self::record_scheme(&mut scheme, &scene_rt, surface.as_ref(), readback.as_ref())?;

        self.ctx = Some(ctx);
        self.surface = surface;
        self.present = present;
        self.capture = capture;
        self.readback = readback;
        self.scene_rt = Some(scene_rt);
        self.scheme = Some(scheme);
        Ok(())
    }

    fn render(&mut self) -> anyhow::Result<()> {
        // ANCHOR: submit
        let scheme = self.scheme.as_mut().unwrap();
        let mut submission = scheme.submit()?;
        learn_goldy_common::take_present_or_capture(
            &mut submission,
            self.present.as_ref(),
            self.readback.as_ref(),
            self.capture.as_mut(),
        )?;
        // ANCHOR_END: submit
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
