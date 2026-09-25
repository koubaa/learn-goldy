//! Shared helpers for Learn Goldy chapter crates.
//!
//! Set `GOLDY_EXAMPLE_CAPTURE` to dump frames instead of opening a window.
//! If the path ends in `.png`, the last captured frame is written as PNG.
//! Otherwise frames are concatenated as packed RGBA8.
//!
//! Optional: `GOLDY_EXAMPLE_CAPTURE_FRAMES` (default 1 for PNG, 75 otherwise),
//! `GOLDY_EXAMPLE_CAPTURE_FPS` (default 15), `GOLDY_EXAMPLE_CAPTURE_WIDTH` /
//! `HEIGHT` (default 640×480).

use goldy::{
    FusionRegionStatus, Lease, LeaseRenderTarget, RenderPipeline, RenderPipelineDesc, Runtime, Scheme, ShaderModule,
    Submission, SurfaceExchange, Texture, TextureFlags, TextureFormat, TextureKind, Transaction,
};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowAttributes, WindowId};

pub fn init_tracing() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .try_init();
}

// ANCHOR: settle
/// Submit `scheme` until automatic fusion has no fused pipeline left compiling.
/// Returns the number of submits. The recorded dispatches run meanwhile.
pub fn settle_fusion(scheme: &mut Scheme) -> anyhow::Result<u32> {
    for frame in 1..=1000 {
        drop(scheme.submit()?);
        let compiling = scheme
            .fusion_report()
            .regions
            .iter()
            .any(|r| r.status == FusionRegionStatus::Compiling);
        if frame >= 3 && !compiling {
            return Ok(frame);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    anyhow::bail!("fused pipelines were still compiling after 1000 submits")
}
// ANCHOR_END: settle

/// Print each fused region and each run that stopped short.
pub fn print_fusion_report(scheme: &Scheme) {
    let report = scheme.fusion_report();
    for region in &report.regions {
        let labels: Vec<String> = region.labels.iter().map(ToString::to_string).collect();
        println!(
            "region [{}]: {:?}, {:?}, forwarded {}, elided {}",
            labels.join(" + "),
            region.tier,
            region.status,
            region.forwarded,
            region.elided
        );
    }
    for rejected in &report.rejected {
        let labels: Vec<String> = rejected.labels.iter().map(ToString::to_string).collect();
        println!("rejected [{}]: {}", labels.join(" + "), rejected.reason);
    }
}

pub fn hidden_window(title: impl Into<String>, width: u32, height: u32) -> WindowAttributes {
    Window::default_attributes()
        .with_title(title.into())
        .with_inner_size(winit::dpi::LogicalSize::new(width, height))
        .with_visible(false)
}

pub fn reveal_window(window: &Window) {
    window.set_visible(true);
}

pub fn render_pipeline(
    device: &Runtime,
    shader: &ShaderModule,
    format: TextureFormat,
    desc: RenderPipelineDesc,
) -> anyhow::Result<RenderPipeline> {
    RenderPipeline::new(
        device,
        shader,
        shader,
        &RenderPipelineDesc {
            target_format: format,
            ..desc
        },
    )
}

pub fn render_pipeline_for_surface(
    device: &Runtime,
    shader: &ShaderModule,
    surface: &SurfaceExchange,
    desc: RenderPipelineDesc,
) -> anyhow::Result<RenderPipeline> {
    render_pipeline(device, shader, surface.format(), desc)
}

pub fn capture_requested() -> bool {
    match std::env::var("GOLDY_EXAMPLE_CAPTURE") {
        Ok(path) => !path.is_empty(),
        Err(_) => false,
    }
}

fn env_u32(key: &str, default: u32) -> u32 {
    std::env::var(key)
        .ok()
        .and_then(|raw| raw.parse().ok())
        .filter(|n| *n > 0)
        .unwrap_or(default)
}

fn env_f32(key: &str, default: f32) -> f32 {
    std::env::var(key)
        .ok()
        .and_then(|raw| raw.parse().ok())
        .filter(|n| *n > 0.0)
        .unwrap_or(default)
}

pub struct CaptureDump {
    path: PathBuf,
    writer: Option<BufWriter<File>>,
    last: Option<Vec<u8>>,
    fps: f32,
    frames: u32,
    written: u32,
    width: u32,
    height: u32,
    png: bool,
}

impl CaptureDump {
    fn capture_size(png: bool) -> (u32, u32, u32, f32) {
        let default_frames = if png { 1 } else { 75 };
        (
            env_u32("GOLDY_EXAMPLE_CAPTURE_WIDTH", 640),
            env_u32("GOLDY_EXAMPLE_CAPTURE_HEIGHT", 480),
            env_u32("GOLDY_EXAMPLE_CAPTURE_FRAMES", default_frames),
            env_f32("GOLDY_EXAMPLE_CAPTURE_FPS", 15.0),
        )
    }

    pub fn from_env() -> anyhow::Result<Self> {
        let path = PathBuf::from(std::env::var("GOLDY_EXAMPLE_CAPTURE").expect("GOLDY_EXAMPLE_CAPTURE"));
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let png = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("png"));
        let (width, height, frames, fps) = Self::capture_size(png);
        let writer = if png {
            None
        } else {
            Some(BufWriter::new(File::create(&path)?))
        };
        Ok(Self {
            path,
            writer,
            last: None,
            fps,
            frames,
            written: 0,
            width,
            height,
            png,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn format() -> TextureFormat {
        TextureFormat::Rgba8Unorm
    }

    pub fn time(&self) -> f32 {
        self.written as f32 / self.fps
    }

    pub fn dt(&self) -> f32 {
        1.0 / self.fps
    }

    pub fn finished(&self) -> bool {
        self.written >= self.frames
    }

    pub fn write_rgba(&mut self, pixels: &[u8]) -> anyhow::Result<()> {
        let expected = (self.width as usize)
            .saturating_mul(self.height as usize)
            .saturating_mul(4);
        anyhow::ensure!(
            pixels.len() == expected,
            "capture frame is {} bytes, expected {expected} ({}x{} rgba)",
            pixels.len(),
            self.width,
            self.height
        );
        if let Some(file) = &mut self.writer {
            file.write_all(pixels)?;
        }
        self.last = Some(pixels.to_vec());
        self.written += 1;
        if self.written >= self.frames {
            if let Some(file) = &mut self.writer {
                file.flush()?;
            }
            if self.png {
                self.write_png()?;
            }
            println!(
                "GOLDY_CAPTURE: wrote {} frames ({}x{}) to {}",
                self.written,
                self.width,
                self.height,
                self.path.display()
            );
        }
        Ok(())
    }

    fn write_png(&self) -> anyhow::Result<()> {
        let pixels = self.last.as_ref().expect("png frame");
        let file = File::create(&self.path)?;
        let mut encoder = png::Encoder::new(file, self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(pixels)?;
        Ok(())
    }
}

/// Offscreen path: copy the scene target into `readback`. Windowed path: bind present.
pub fn bind_present_or_copy(
    scheme: &mut Scheme,
    scene_rt: &Lease<LeaseRenderTarget>,
    surface: Option<&SurfaceExchange>,
    readback: Option<&Texture>,
) -> anyhow::Result<Option<Transaction>> {
    if let Some(surface) = surface {
        Ok(Some(surface.bind_render_target(scheme, scene_rt)?))
    } else {
        scheme.copy_to_texture(scene_rt, readback.expect("capture readback"))?;
        Ok(None)
    }
}

/// Present the surface claim, or realize host bytes from the capture texture.
pub fn take_present_or_capture(
    submission: &mut Submission,
    present: Option<&Transaction>,
    readback: Option<&Texture>,
    capture: Option<&mut CaptureDump>,
) -> anyhow::Result<()> {
    if let Some(present) = present {
        (submission >> present).take()?;
    } else {
        let readback = readback.expect("capture readback");
        let pixels = (submission >> &**readback).take_bytes()?;
        capture.expect("capture dump").write_rgba(&pixels)?;
    }
    Ok(())
}

pub fn capture_readback(device: &Runtime, width: u32, height: u32) -> anyhow::Result<Texture> {
    device.acquire_texture(
        width,
        height,
        TextureFormat::Rgba8Unorm,
        TextureKind::Direct,
        TextureFlags::COPY_SRC | TextureFlags::COPY_DST,
        None,
    )
}

pub fn run_limit_secs() -> Option<f64> {
    for key in ["GOLDY_EXAMPLE_TIMEOUT", "EXAMPLE_TIMEOUT"] {
        if let Ok(raw) = std::env::var(key) {
            if let Ok(secs) = raw.parse::<f64>() {
                if secs > 0.0 {
                    return Some(secs);
                }
            }
        }
    }
    None
}

pub fn exit_if_timed_out(event_loop: &ActiveEventLoop, start: Instant) {
    if let Some(limit) = run_limit_secs() {
        if start.elapsed() >= Duration::from_secs_f64(limit) {
            event_loop.exit();
        }
    }
}

/// Windowed / headless runner used from chapter 2 onward.
pub trait Scene {
    fn title() -> &'static str;
    fn size() -> (u32, u32) {
        (800, 600)
    }
    fn init(&mut self, window: Option<&Window>) -> anyhow::Result<()>;
    fn render(&mut self) -> anyhow::Result<()>;
    fn capture_done(&self) -> bool;
    fn resize(&mut self, size: PhysicalSize<u32>) {
        let _ = size;
    }
}

struct Handler<S: Scene> {
    scene: S,
    window: Option<Arc<Window>>,
    start: Instant,
}

impl<S: Scene> ApplicationHandler for Handler<S> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let (width, height) = S::size();
            let window = Arc::new(
                event_loop
                    .create_window(hidden_window(S::title(), width, height))
                    .expect("window"),
            );
            self.window = Some(window.clone());
            if let Err(e) = self.scene.init(Some(window.as_ref())) {
                tracing::error!("GPU init failed: {e:#}");
                event_loop.exit();
                return;
            }
            if let Err(e) = self.scene.render() {
                tracing::error!("First frame error: {e:#}");
            }
            reveal_window(&window);
            window.request_redraw();
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        exit_if_timed_out(event_loop, self.start);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. } if event.state.is_pressed() => {
                if matches!(event.logical_key, Key::Named(NamedKey::Escape)) {
                    event_loop.exit();
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.scene.render() {
                    tracing::error!("Render error: {e:#}");
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::Resized(size) => {
                self.scene.resize(size);
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

pub fn run_scene<S: Scene>(mut scene: S) -> anyhow::Result<()> {
    init_tracing();
    if capture_requested() {
        scene.init(None)?;
        while !scene.capture_done() {
            scene.render()?;
        }
        return Ok(());
    }

    println!("{} — press Escape to exit", S::title());
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.run_app(&mut Handler {
        scene,
        window: None,
        start: Instant::now(),
    })?;
    Ok(())
}
