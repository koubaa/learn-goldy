//! Chapter 6 — Instancing. CPU-filled instance parcel, one draw of many quads.

use goldy::{
    Buffer, BufferKind, Color, Instance, Lease, LeaseRenderTarget, NodeAccess, PrimitiveTopology, RenderPipeline,
    RenderPipelineDesc, RequestAdapterOptions, RuntimeDescriptor, Scheme, ShaderModule, SurfaceConfig, SurfaceExchange,
    TargetLoad, Texture, TextureFormat, Transaction, VertexBufferLayout,
};
use learn_goldy_common::{capture_readback, render_pipeline, run_scene, CaptureDump, Scene};
use std::sync::Arc;
use winit::dpi::PhysicalSize;
use winit::window::Window;

const GRID: u32 = 12;
const NUM: u32 = GRID * GRID;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct QuadInstance {
    position: [f32; 2],
    rotation: f32,
    scale: f32,
    color: [f32; 4],
}
impl goldy::StructuredBufferElement for QuadInstance {}

struct App {
    ctx: Option<goldy::Context>,
    device: Option<Arc<goldy::Runtime>>,
    shader: Option<ShaderModule>,
    pipeline: Option<RenderPipeline>,
    instances: Option<Buffer>,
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
            device: None,
            shader: None,
            pipeline: None,
            instances: None,
            surface: None,
            present: None,
            capture: None,
            readback: None,
            scene_rt: None,
            scheme: None,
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
                vertex_layout: VertexBufferLayout::empty(),
                topology: PrimitiveTopology::TriangleList,
                ..Default::default()
            },
        )
    }

    // ANCHOR: record
    fn record_pass(
        scheme: &mut Scheme,
        pipeline: &RenderPipeline,
        instances: &Buffer,
        scene_rt: &Lease<LeaseRenderTarget>,
    ) {
        let mut pass = scheme.render_pass("instances", scene_rt, TargetLoad::Clear(Color::BLACK));
        pass.with_parcel(instances, NodeAccess::Read);
        pass.set_pipeline(pipeline);
        pass.draw(0..6, 0..NUM);
        pass.finish();
    }
    // ANCHOR_END: record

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
}

impl Scene for App {
    fn title() -> &'static str {
        "Learn Goldy — Instancing"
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

        // ANCHOR: instances
        let mut quads = Vec::with_capacity(NUM as usize);
        for y in 0..GRID {
            for x in 0..GRID {
                let u = x as f32 / (GRID - 1) as f32;
                let v = y as f32 / (GRID - 1) as f32;
                quads.push(QuadInstance {
                    position: [u * 1.6 - 0.8, v * 1.6 - 0.8],
                    rotation: (x + y) as f32 * 0.2,
                    scale: 0.05,
                    color: [u, 0.4, v, 1.0],
                });
            }
        }
        let instances = device.acquire_buffer_with_data(&quads, BufferKind::Scattered)?;
        // ANCHOR_END: instances

        let shader = ShaderModule::from_slang(&device, include_str!("../../shaders/instancing_render.slang"))?;
        let pipeline = Self::create_pipeline(&device, &shader, format)?;
        let mut scheme = Scheme::new(&ctx);
        let scene_rt = ctx.lease_render_target(width.max(1), height.max(1), format, None)?;
        Self::record_pass(&mut scheme, &pipeline, &instances, &scene_rt);
        let present = Self::bind_frame(&mut scheme, &scene_rt, surface.as_ref(), readback.as_ref())?;

        self.ctx = Some(ctx);
        self.device = Some(device);
        self.shader = Some(shader);
        self.pipeline = Some(pipeline);
        self.instances = Some(instances);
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
        let (width, height) = surface.size();
        let (Some(ctx), Some(device), Some(shader), Some(instances)) = (
            self.ctx.as_ref(),
            self.device.as_ref(),
            self.shader.as_ref(),
            self.instances.as_ref(),
        ) else {
            return;
        };
        if let Ok(pipeline) = Self::create_pipeline(device, shader, format) {
            self.pipeline = Some(pipeline);
            let pipeline = self.pipeline.as_ref().unwrap();
            let mut scheme = Scheme::new(ctx);
            if let Ok(rt) = ctx.lease_render_target(width.max(1), height.max(1), format, None) {
                Self::record_pass(&mut scheme, pipeline, instances, &rt);
                if let Ok(present) = Self::bind_frame(&mut scheme, &rt, self.surface.as_ref(), None) {
                    self.present = present;
                    self.scheme = Some(scheme);
                    self.scene_rt = Some(rt);
                }
            }
        }
    }
}

fn main() -> anyhow::Result<()> {
    run_scene(App::new())
}
