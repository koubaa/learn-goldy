//! Chapter 5 — Textures and samplers.

use goldy::{
    types::{AddressMode, FilterMode, SamplerDesc, TextureFlags, TextureFormat, TextureKind},
    Buffer, BufferKind, Color, Instance, Lease, LeaseRenderTarget, NodeAccess, Parcel, RenderPipeline,
    RenderPipelineDesc, RequestAdapterOptions, RuntimeDescriptor, Sampler, Scheme, ShaderBinding, ShaderModule,
    SurfaceConfig, SurfaceExchange, TargetLoad, Texture, Transaction, Vertex2DUv,
};
use learn_goldy_common::{capture_readback, render_pipeline, run_scene, CaptureDump, Scene};
use std::sync::Arc;
use winit::dpi::PhysicalSize;
use winit::window::Window;

const TEXTURED_SHADER: &str = r#"
import goldy_exp;

[goldy_vertex]
FullscreenVarying vs_main(FullscreenVertex input) {
    return vs_fullscreen(input);
}

[goldy_fragment]
float4 fs_main(Interpolated<float4> tex, Filter smp, FullscreenVarying input) : SV_Target {
    return tex.Sample(smp, input.uv);
}
"#;

fn generate_checkerboard(width: u32, height: u32, checker_size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let cx = (x / checker_size) % 2;
            let cy = (y / checker_size) % 2;
            if (cx + cy).is_multiple_of(2) {
                data.extend_from_slice(&[255, 255, 255, 255]);
            } else {
                data.extend_from_slice(&[50, 100, 200, 255]);
            }
        }
    }
    data
}

const QUAD_VERTICES: [Vertex2DUv; 6] = [
    Vertex2DUv {
        position: [-1.0, -1.0],
        uv: [0.0, 1.0],
    },
    Vertex2DUv {
        position: [1.0, -1.0],
        uv: [1.0, 1.0],
    },
    Vertex2DUv {
        position: [1.0, 1.0],
        uv: [1.0, 0.0],
    },
    Vertex2DUv {
        position: [-1.0, -1.0],
        uv: [0.0, 1.0],
    },
    Vertex2DUv {
        position: [1.0, 1.0],
        uv: [1.0, 0.0],
    },
    Vertex2DUv {
        position: [-1.0, 1.0],
        uv: [0.0, 0.0],
    },
];

struct App {
    ctx: Option<goldy::Context>,
    device: Option<Arc<goldy::Runtime>>,
    shader: Option<ShaderModule>,
    pipeline: Option<RenderPipeline>,
    vertex_buffer: Option<Buffer>,
    texture: Option<Texture>,
    sampler: Option<Sampler>,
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
            vertex_buffer: None,
            texture: None,
            sampler: None,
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
                vertex_layout: Vertex2DUv::layout(),
                ..Default::default()
            },
        )
    }

    // ANCHOR: record
    fn record_pass(
        scheme: &mut Scheme,
        pipeline: &RenderPipeline,
        vertex_buffer: &Buffer,
        texture: &Parcel,
        sampler: &Sampler,
        scene_rt: &Lease<LeaseRenderTarget>,
    ) {
        let bindings = [
            ShaderBinding::read("tex", texture),
            ShaderBinding::sampler("smp", sampler),
        ];
        let mut pass = scheme.render_pass(
            "textured_quad",
            scene_rt,
            TargetLoad::Clear(Color {
                r: 0.1,
                g: 0.1,
                b: 0.15,
                a: 1.0,
            }),
        );
        pass.with_shader_bindings(&bindings);
        pass.with_parcel(vertex_buffer, NodeAccess::Read);
        pass.set_pipeline(pipeline);
        pass.set_vertex_buffer(0, vertex_buffer);
        pass.draw(0..6, 0..1);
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
        "Learn Goldy — Textures"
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

        let shader = ShaderModule::from_slang(&device, TEXTURED_SHADER)?;
        // ANCHOR: texture
        let tex_data = generate_checkerboard(256, 256, 32);
        let texture = device.acquire_texture(
            256,
            256,
            TextureFormat::Rgba8Unorm,
            TextureKind::Interpolated,
            TextureFlags::COPY_DST,
            Some(&tex_data),
        )?;
        let sampler = Sampler::new(
            &device,
            &SamplerDesc {
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                mipmap_filter: FilterMode::Nearest,
                address_mode_u: AddressMode::Repeat,
                address_mode_v: AddressMode::Repeat,
                address_mode_w: AddressMode::Repeat,
                max_anisotropy: 1.0,
                compare: None,
                lod_min_clamp: 0.0,
                lod_max_clamp: 32.0,
            },
        )?;
        // ANCHOR_END: texture

        let pipeline = Self::create_pipeline(&device, &shader, format)?;
        let vertex_buffer = device.acquire_buffer_with_data(&QUAD_VERTICES, BufferKind::Scattered)?;
        let mut scheme = Scheme::new(&ctx);
        let scene_rt = ctx.lease_render_target(width.max(1), height.max(1), format, None)?;
        Self::record_pass(&mut scheme, &pipeline, &vertex_buffer, &texture, &sampler, &scene_rt);
        let present = Self::bind_frame(&mut scheme, &scene_rt, surface.as_ref(), readback.as_ref())?;

        self.ctx = Some(ctx);
        self.device = Some(device);
        self.shader = Some(shader);
        self.pipeline = Some(pipeline);
        self.vertex_buffer = Some(vertex_buffer);
        self.texture = Some(texture);
        self.sampler = Some(sampler);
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
        let (Some(ctx), Some(device), Some(shader), Some(vb), Some(tex), Some(smp)) = (
            self.ctx.as_ref(),
            self.device.as_ref(),
            self.shader.as_ref(),
            self.vertex_buffer.as_ref(),
            self.texture.as_ref(),
            self.sampler.as_ref(),
        ) else {
            return;
        };
        if let Ok(pipeline) = Self::create_pipeline(device, shader, format) {
            self.pipeline = Some(pipeline);
            let pipeline = self.pipeline.as_ref().unwrap();
            let mut scheme = Scheme::new(ctx);
            if let Ok(rt) = ctx.lease_render_target(width.max(1), height.max(1), format, None) {
                Self::record_pass(&mut scheme, pipeline, vb, tex, smp, &rt);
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
