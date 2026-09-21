//! Chapter 8 — Resize and re-record.
//!
//! Changing the surface size (or any bound lease) invalidates retained command
//! buffers. Data writes through a deposit do not.

use goldy::{
    shader::builtins, Buffer, BufferKind, Color, Instance, Lease, LeaseRenderTarget, NodeAccess, RenderPipeline,
    RenderPipelineDesc, RequestAdapterOptions, RuntimeDescriptor, Scheme, ShaderModule, SurfaceConfig, SurfaceExchange,
    TargetLoad, Texture, TextureFormat, Transaction, Vertex2D,
};
use learn_goldy_common::{capture_readback, render_pipeline, run_scene, CaptureDump, Scene};
use std::sync::Arc;
use winit::dpi::PhysicalSize;
use winit::window::Window;

struct App {
    ctx: Option<goldy::Context>,
    device: Option<Arc<goldy::Runtime>>,
    shader: Option<ShaderModule>,
    pipeline: Option<RenderPipeline>,
    vertex_buffer: Option<Buffer>,
    surface: Option<SurfaceExchange>,
    present: Option<Transaction>,
    capture: Option<CaptureDump>,
    readback: Option<Texture>,
    scene_rt: Option<Lease<LeaseRenderTarget>>,
    scheme: Option<Scheme>,
    rerecords: u32,
}

impl App {
    fn new() -> Self {
        Self {
            ctx: None,
            device: None,
            shader: None,
            pipeline: None,
            vertex_buffer: None,
            surface: None,
            present: None,
            capture: None,
            readback: None,
            scene_rt: None,
            scheme: None,
            rerecords: 0,
        }
    }

    fn create_pipeline(
        device: &goldy::Runtime,
        shader: &ShaderModule,
        format: TextureFormat,
    ) -> anyhow::Result<RenderPipeline> {
        render_pipeline(
            device,
            shader,
            format,
            RenderPipelineDesc {
                vertex_layout: Vertex2D::layout(),
                ..Default::default()
            },
        )
    }

    fn record_pass(
        scheme: &mut Scheme,
        pipeline: &RenderPipeline,
        vertex_buffer: &Buffer,
        scene_rt: &Lease<LeaseRenderTarget>,
    ) {
        let bg = Color {
            r: 0.08,
            g: 0.12,
            b: 0.18,
            a: 1.0,
        };
        let mut pass = scheme.render_pass("triangle", scene_rt, TargetLoad::Clear(bg));
        pass.with_parcel(vertex_buffer, NodeAccess::Read);
        pass.set_pipeline(pipeline);
        pass.set_vertex_buffer(0, vertex_buffer);
        pass.draw(0..3, 0..1);
        pass.finish();
    }

    fn bind_frame(
        scheme: &mut Scheme,
        scene_rt: &Lease<LeaseRenderTarget>,
        surface: Option<&SurfaceExchange>,
        readback: Option<&Texture>,
    ) -> anyhow::Result<Option<Transaction>> {
        if let Some(surface) = surface {
            Ok(Some(surface.bind_render_target(scheme, scene_rt)?))
        } else {
            scheme.copy_to_texture(scene_rt, readback.expect("capture"))?;
            Ok(None)
        }
    }

    // ANCHOR: rerecord
    fn rerecord(&mut self) -> anyhow::Result<()> {
        let surface = self.surface.as_ref().ok_or_else(|| anyhow::anyhow!("no surface"))?;
        let format = surface.format();
        let (width, height) = surface.size();
        let ctx = self.ctx.as_ref().unwrap();
        let pipeline = self.pipeline.as_ref().unwrap();
        let vertex_buffer = self.vertex_buffer.as_ref().unwrap();

        let mut scheme = Scheme::new(ctx);
        let scene_rt = ctx.lease_render_target(width.max(1), height.max(1), format, None)?;
        Self::record_pass(&mut scheme, pipeline, vertex_buffer, &scene_rt);
        let present = Self::bind_frame(&mut scheme, &scene_rt, Some(surface), None)?;
        self.present = present;
        self.scheme = Some(scheme);
        self.scene_rt = Some(scene_rt);
        self.rerecords += 1;
        println!("re-recorded scheme (count={})", self.rerecords);
        Ok(())
    }
    // ANCHOR_END: rerecord
}

impl Scene for App {
    fn title() -> &'static str {
        "Learn Goldy — Resize"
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

        let vertices = [
            Vertex2D::new(0.0, -0.5, Color::RED),
            Vertex2D::new(-0.5, 0.5, Color::GREEN),
            Vertex2D::new(0.5, 0.5, Color::BLUE),
        ];
        let vertex_buffer = device.acquire_buffer_with_data(&vertices, BufferKind::Scattered)?;
        let shader = ShaderModule::from_slang(&device, builtins::VERTEX_COLOR_2D)?;
        let pipeline = Self::create_pipeline(&device, &shader, format)?;
        let mut scheme = Scheme::new(&ctx);
        let scene_rt = ctx.lease_render_target(width.max(1), height.max(1), format, None)?;
        Self::record_pass(&mut scheme, &pipeline, &vertex_buffer, &scene_rt);
        let present = Self::bind_frame(&mut scheme, &scene_rt, surface.as_ref(), readback.as_ref())?;

        self.ctx = Some(ctx);
        self.device = Some(device);
        self.shader = Some(shader);
        self.pipeline = Some(pipeline);
        self.vertex_buffer = Some(vertex_buffer);
        self.surface = surface;
        self.present = present;
        self.capture = capture;
        self.readback = readback;
        self.scene_rt = Some(scene_rt);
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
        if size.width == 0 || size.height == 0 {
            return;
        }
        let Some(surface) = self.surface.as_mut() else {
            return;
        };
        let _ = surface.resize(size.width, size.height);
        let format = surface.format();
        if let (Some(device), Some(shader)) = (self.device.as_ref(), self.shader.as_ref()) {
            if let Ok(pipeline) = Self::create_pipeline(device, shader, format) {
                self.pipeline = Some(pipeline);
            }
        }
        let _ = self.rerecord();
    }
}

fn main() -> anyhow::Result<()> {
    run_scene(App::new())
}
