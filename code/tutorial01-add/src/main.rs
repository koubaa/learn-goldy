//! Chapter 1 — A complete Goldy program: add two buffers on the GPU.
//!
//! No window. The kernel is Rust. The rest of the book names the pieces
//! you already wrote here.

use goldy::{BufferKind, Instance, RequestAdapterOptions, RuntimeDescriptor, Scheme};
use learn_goldy_common::init_tracing;

// ANCHOR: kernel
#[goldy::compute(workgroup_size = [64, 1, 1])]
fn add(x: &[f32], y: &mut [f32]) {
    let i = goldy::gpu::global_id().x;
    if i < y.len() {
        y[i] = x[i] + y[i];
    }
}
// ANCHOR_END: kernel

fn main() -> anyhow::Result<()> {
    init_tracing();

    // ANCHOR: program
    let instance = Instance::new()?;
    let runtime = instance
        .request_adapter(&RequestAdapterOptions::default())?
        .request_runtime(&RuntimeDescriptor::default())?;
    let ctx = runtime.create_context()?;

    let x = runtime.acquire_buffer_with_data(&[1.0f32, 2.0, 3.0, 4.0], BufferKind::Scattered)?;
    let y = runtime.acquire_buffer_with_data(&[10.0f32, 20.0, 30.0, 40.0], BufferKind::Scattered)?;
    let kernel = add::Kernel::prepare(&runtime)?;

    let mut scheme = Scheme::new(&ctx);
    kernel.record(&mut scheme, "add", &x, &y).over_1d(4);

    let mut submission = scheme.submit()?;
    let y_out = (&mut submission >> &*y).take::<f32>()?;
    // ANCHOR_END: program

    println!("y = {:?}", &y_out[..]);
    assert_eq!(&y_out[..], &[11.0, 22.0, 33.0, 44.0]);
    Ok(())
}
