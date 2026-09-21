//! Chapter 10 — Ping-pong and inaugural claims (Game of Life).

use goldy::{
    field, Buffer, ComputePipeline, Init, Instance, Lease, LeaseRenderTarget, NodeAccess, PrimitiveTopology,
    RenderPipeline, RenderPipelineDesc, RequestAdapterOptions, RuntimeDescriptor, Scheme, ShaderModule, SurfaceConfig,
    SurfaceExchange, TargetLoad, Texture, TextureFormat, Transaction, VertexBufferLayout,
};
use learn_goldy_common::{capture_readback, render_pipeline, run_scene, CaptureDump, Scene};
use std::sync::Arc;
use winit::dpi::PhysicalSize;
use winit::window::Window;

const GRID: u32 = 128;
const CELL_COUNT: u32 = GRID * GRID;

fn seed() -> Vec<u32> {
    let mut cells = vec![0u32; CELL_COUNT as usize];
    let gun = [
        (1, 5),
        (1, 6),
        (2, 5),
        (2, 6),
        (11, 5),
        (11, 6),
        (11, 7),
        (12, 4),
        (12, 8),
        (13, 3),
        (13, 9),
        (14, 3),
        (14, 9),
        (15, 6),
        (16, 4),
        (16, 8),
        (17, 5),
        (17, 6),
        (17, 7),
        (18, 6),
        (21, 3),
        (21, 4),
        (21, 5),
        (22, 3),
        (22, 4),
        (22, 5),
        (23, 2),
        (23, 6),
        (25, 1),
        (25, 2),
        (25, 6),
        (25, 7),
        (35, 3),
        (35, 4),
        (36, 3),
        (36, 4),
    ];
    for (x, y) in gun {
        cells[((y + 10) * GRID + (x + 10)) as usize] = 1;
    }
    cells
}

struct Side {
    scheme: Scheme,
    present: Option<Transaction>,
}

struct App {
    ctx: Option<goldy::Context>,
    device: Option<Arc<goldy::Runtime>>,
    compute: Option<ComputePipeline>,
    render_shader: Option<ShaderModule>,
    render_pipeline: Option<RenderPipeline>,
    cells: Option<Buffer>,
    surface: Option<SurfaceExchange>,
    capture: Option<CaptureDump>,
    readback: Option<Texture>,
    ab: Option<Side>,
    ba: Option<Side>,
    use_ab: bool,
}

impl App {
    fn new() -> Self {
        Self {
            ctx: None,
            device: None,
            compute: None,
            render_shader: None,
            render_pipeline: None,
            cells: None,
            surface: None,
            capture: None,
            readback: None,
            ab: None,
            ba: None,
            use_ab: true,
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
                vertex_layout: VertexBufferLayout::default(),
                topology: PrimitiveTopology::TriangleList,
                ..Default::default()
            },
        )
    }

    // ANCHOR: record
    fn record_scheme(
        scheme: &mut Scheme,
        cells: &Buffer,
        read_field: &str,
        write_field: &str,
        compute: &ComputePipeline,
        render: &RenderPipeline,
        scene_rt: &Lease<LeaseRenderTarget>,
    ) {
        scheme
            .node("game_of_life", compute)
            .with_parcel(&cells[read_field], NodeAccess::Read)
            .with_parcel(&cells[write_field], NodeAccess::Overwrite)
            .dispatch(GRID.div_ceil(8), GRID.div_ceil(8), 1);

        let mut pass = scheme.render_pass("game_of_life_render", scene_rt, TargetLoad::Discard);
        pass.with_parcel(&cells[write_field], NodeAccess::Read);
        pass.set_pipeline(render);
        pass.draw(0..3, 0..1);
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

    #[allow(clippy::too_many_arguments)]
    fn build_side(
        ctx: &goldy::Context,
        cells: &Buffer,
        read: &str,
        write: &str,
        compute: &ComputePipeline,
        render: &RenderPipeline,
        format: TextureFormat,
        width: u32,
        height: u32,
        surface: Option<&SurfaceExchange>,
        readback: Option<&Texture>,
    ) -> anyhow::Result<Side> {
        let mut scheme = Scheme::new(ctx);
        let rt = ctx.lease_render_target(width.max(1), height.max(1), format, None)?;
        Self::record_scheme(&mut scheme, cells, read, write, compute, render, &rt);
        let present = Self::bind_frame(&mut scheme, &rt, surface, readback)?;
        Ok(Side { scheme, present })
    }
}

impl Scene for App {
    fn title() -> &'static str {
        "Learn Goldy — Game of Life"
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

        let initial = seed();
        let cells = device.acquire_record([field("a", Init::data(&initial)), field("b", Init::data(&initial))])?;
        let compute_shader = ShaderModule::from_slang(&device, include_str!("../../shaders/game_of_life.slang"))?;
        let render_shader = ShaderModule::from_slang(&device, include_str!("../../shaders/game_of_life_render.slang"))?;
        let compute = ComputePipeline::new(&device, &compute_shader)?;
        let render = Self::create_pipeline(&device, &render_shader, format)?;

        let ab = Self::build_side(
            &ctx,
            &cells,
            "a",
            "b",
            &compute,
            &render,
            format,
            width,
            height,
            surface.as_ref(),
            readback.as_ref(),
        )?;
        let ba = Self::build_side(
            &ctx,
            &cells,
            "b",
            "a",
            &compute,
            &render,
            format,
            width,
            height,
            surface.as_ref(),
            readback.as_ref(),
        )?;

        self.ctx = Some(ctx);
        self.device = Some(device);
        self.compute = Some(compute);
        self.render_shader = Some(render_shader);
        self.render_pipeline = Some(render);
        self.cells = Some(cells);
        self.surface = surface;
        self.capture = capture;
        self.readback = readback;
        self.ab = Some(ab);
        self.ba = Some(ba);
        Ok(())
    }

    fn render(&mut self) -> anyhow::Result<()> {
        let side = if self.use_ab {
            self.ab.as_mut().unwrap()
        } else {
            self.ba.as_mut().unwrap()
        };
        let mut submission = side.scheme.submit()?;
        learn_goldy_common::take_present_or_capture(
            &mut submission,
            side.present.as_ref(),
            self.readback.as_ref(),
            self.capture.as_mut(),
        )?;
        self.use_ab = !self.use_ab;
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
        let (Some(ctx), Some(device), Some(shader), Some(compute), Some(cells)) = (
            self.ctx.as_ref(),
            self.device.as_ref(),
            self.render_shader.as_ref(),
            self.compute.as_ref(),
            self.cells.as_ref(),
        ) else {
            return;
        };
        if let Ok(render) = Self::create_pipeline(device, shader, format) {
            self.render_pipeline = Some(render);
            let render = self.render_pipeline.as_ref().unwrap();
            if let (Ok(ab), Ok(ba)) = (
                Self::build_side(
                    ctx,
                    cells,
                    "a",
                    "b",
                    compute,
                    render,
                    format,
                    width,
                    height,
                    self.surface.as_ref(),
                    None,
                ),
                Self::build_side(
                    ctx,
                    cells,
                    "b",
                    "a",
                    compute,
                    render,
                    format,
                    width,
                    height,
                    self.surface.as_ref(),
                    None,
                ),
            ) {
                self.ab = Some(ab);
                self.ba = Some(ba);
            }
        }
    }
}

fn main() -> anyhow::Result<()> {
    run_scene(App::new())
}
