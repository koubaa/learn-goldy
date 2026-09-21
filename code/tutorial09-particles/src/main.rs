//! Chapter 9 — Compute meets graphics (update particles, then draw them).

use goldy::{
    Buffer, BufferFlags, BufferKind, Color, ComputePipeline, DepositTarget, DepositTransaction, Instance, Lease,
    LeaseRenderTarget, MemoryExchange, NodeAccess, PrimitiveTopology, RenderPipeline, RenderPipelineDesc,
    RequestAdapterOptions, RuntimeDescriptor, Scheme, ShaderModule, SurfaceConfig, SurfaceExchange, TargetLoad,
    Texture, TextureFormat, Transaction, VertexBufferLayout,
};
use learn_goldy_common::{capture_readback, render_pipeline, run_scene, CaptureDump, Scene};
use std::sync::Arc;
use std::time::Instant;
use winit::dpi::PhysicalSize;
use winit::window::Window;

const NUM_PARTICLES: u32 = 1024;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Particle {
    position: [f32; 2],
    velocity: [f32; 2],
}
impl goldy::StructuredBufferElement for Particle {}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct SimParams {
    delta_time: f32,
}
impl goldy::StructuredBufferElement for SimParams {}

struct App {
    ctx: Option<goldy::Context>,
    device: Option<Arc<goldy::Runtime>>,
    compute_pipeline: Option<ComputePipeline>,
    render_shader: Option<ShaderModule>,
    render_pipeline: Option<RenderPipeline>,
    particle_buffer: Option<Buffer>,
    params_buffer: Option<Buffer>,
    surface: Option<SurfaceExchange>,
    present: Option<Transaction>,
    capture: Option<CaptureDump>,
    readback: Option<Texture>,
    scene_rt: Option<Lease<LeaseRenderTarget>>,
    scheme: Option<Scheme>,
    upload_scheme: Option<Scheme>,
    params_deposit: Option<DepositTransaction>,
    last: Instant,
}

impl App {
    fn new() -> Self {
        Self {
            ctx: None,
            device: None,
            compute_pipeline: None,
            render_shader: None,
            render_pipeline: None,
            particle_buffer: None,
            params_buffer: None,
            surface: None,
            present: None,
            capture: None,
            readback: None,
            scene_rt: None,
            scheme: None,
            upload_scheme: None,
            params_deposit: None,
            last: Instant::now(),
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
    fn record_scheme(
        scheme: &mut Scheme,
        compute_pipeline: &ComputePipeline,
        render_pipeline: &RenderPipeline,
        particles: &Buffer,
        params: &Buffer,
        scene_rt: &Lease<LeaseRenderTarget>,
    ) {
        scheme
            .node("update_particles", compute_pipeline)
            .with_parcel(particles, NodeAccess::ReadWrite)
            .with_parcel(params, NodeAccess::Read)
            .dispatch(NUM_PARTICLES.div_ceil(64), 1, 1);

        let mut pass = scheme.render_pass(
            "particles",
            scene_rt,
            TargetLoad::Clear(Color {
                r: 0.03,
                g: 0.02,
                b: 0.08,
                a: 1.0,
            }),
        );
        pass.with_parcel(particles, NodeAccess::Read);
        pass.set_pipeline(render_pipeline);
        pass.draw(0..6, 0..NUM_PARTICLES);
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
        "Learn Goldy — Particles"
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

        let mut particles = Vec::with_capacity(NUM_PARTICLES as usize);
        for i in 0..NUM_PARTICLES {
            let t = i as f32 / NUM_PARTICLES as f32;
            let angle = t * std::f32::consts::TAU * 5.0;
            let radius = 0.1 + t * 0.6;
            particles.push(Particle {
                position: [radius * angle.cos(), radius * angle.sin()],
                velocity: [angle.sin() * 0.3, -angle.cos() * 0.3],
            });
        }
        let particle_buffer = device.acquire_buffer_with_data(&particles, BufferKind::Scattered)?;
        let params_buffer = device.acquire_buffer_sized::<SimParams>(1, BufferKind::Broadcast, BufferFlags::empty())?;

        let compute_shader = ShaderModule::from_slang(&device, include_str!("../../shaders/particle_update.slang"))?;
        let render_shader = ShaderModule::from_slang(&device, include_str!("../../shaders/particle_render.slang"))?;
        let compute_pipeline = ComputePipeline::new(&device, &compute_shader)?;
        let render_pipeline = Self::create_pipeline(&device, &render_shader, format)?;

        let mut scheme = Scheme::new(&ctx);
        let scene_rt = ctx.lease_render_target(width.max(1), height.max(1), format, None)?;
        Self::record_scheme(
            &mut scheme,
            &compute_pipeline,
            &render_pipeline,
            &particle_buffer,
            &params_buffer,
            &scene_rt,
        );
        let present = Self::bind_frame(&mut scheme, &scene_rt, surface.as_ref(), readback.as_ref())?;

        let mut upload_scheme = Scheme::new(&ctx);
        let params_deposit = MemoryExchange::new(&ctx).bind_deposit(
            &mut upload_scheme,
            DepositTarget::buffer(&params_buffer, std::mem::size_of::<SimParams>() as u64),
        )?;

        self.ctx = Some(ctx);
        self.device = Some(device);
        self.compute_pipeline = Some(compute_pipeline);
        self.render_shader = Some(render_shader);
        self.render_pipeline = Some(render_pipeline);
        self.particle_buffer = Some(particle_buffer);
        self.params_buffer = Some(params_buffer);
        self.surface = surface;
        self.present = present;
        self.capture = capture;
        self.readback = readback;
        self.scene_rt = Some(scene_rt);
        self.scheme = Some(scheme);
        self.upload_scheme = Some(upload_scheme);
        self.params_deposit = Some(params_deposit);
        Ok(())
    }

    fn render(&mut self) -> anyhow::Result<()> {
        let dt = self
            .capture
            .as_ref()
            .map(CaptureDump::dt)
            .unwrap_or_else(|| self.last.elapsed().as_secs_f32())
            .min(0.05);
        self.last = Instant::now();
        self.params_deposit
            .as_ref()
            .unwrap()
            .write(0, bytemuck::bytes_of(&SimParams { delta_time: dt }))?;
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
        let format = surface.format();
        let (width, height) = surface.size();
        let (Some(ctx), Some(device), Some(shader), Some(compute), Some(particles), Some(params)) = (
            self.ctx.as_ref(),
            self.device.as_ref(),
            self.render_shader.as_ref(),
            self.compute_pipeline.as_ref(),
            self.particle_buffer.as_ref(),
            self.params_buffer.as_ref(),
        ) else {
            return;
        };
        if let Ok(pipeline) = Self::create_pipeline(device, shader, format) {
            self.render_pipeline = Some(pipeline);
            let pipeline = self.render_pipeline.as_ref().unwrap();
            let mut scheme = Scheme::new(ctx);
            if let Ok(rt) = ctx.lease_render_target(width.max(1), height.max(1), format, None) {
                Self::record_scheme(&mut scheme, compute, pipeline, particles, params, &rt);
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
