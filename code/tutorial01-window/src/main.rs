//! Chapter 1 — Dependencies and the window.
//!
//! Opens a winit window and lists Goldy adapters. No scheme yet.

use goldy::{Instance, RequestAdapterOptions, RuntimeDescriptor};
use std::sync::Arc;
use std::time::Instant;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

// ANCHOR: gpu
fn print_adapters() -> anyhow::Result<()> {
    let instance = Instance::new()?;
    println!("Available GPUs:");
    for adapter in instance.enumerate_adapters() {
        println!("  {} ({:?})", adapter.name(), adapter.device_type());
    }
    let runtime = instance
        .request_adapter(&RequestAdapterOptions::default())?
        .request_runtime(&RuntimeDescriptor::default())?;
    println!("Using: {}", runtime.adapter().name());
    Ok(())
}
// ANCHOR_END: gpu

struct App {
    window: Option<Arc<Window>>,
    start: Instant,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window = Arc::new(
                event_loop
                    .create_window(learn_goldy_common::hidden_window("Learn Goldy — Window", 800, 600))
                    .expect("window"),
            );
            if let Err(e) = print_adapters() {
                eprintln!("Goldy init failed: {e:#}");
                event_loop.exit();
                return;
            }
            learn_goldy_common::reveal_window(&window);
            self.window = Some(window);
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        learn_goldy_common::exit_if_timed_out(event_loop, self.start);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. } if event.state.is_pressed() => {
                if matches!(event.logical_key, Key::Named(NamedKey::Escape)) {
                    event_loop.exit();
                }
            }
            _ => {}
        }
    }
}

fn main() -> anyhow::Result<()> {
    learn_goldy_common::init_tracing();
    if learn_goldy_common::capture_requested() {
        print_adapters()?;
        return Ok(());
    }
    println!("Learn Goldy — chapter 1. Press Escape to exit.");
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);
    event_loop.run_app(&mut App {
        window: None,
        start: Instant::now(),
    })?;
    Ok(())
}
