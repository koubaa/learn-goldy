//! Chapter 19 — Rust compute kernels and tensor algebra (experimental on this branch).

use goldy::{
    BufferKind, Instance, RequestAdapterOptions, RuntimeDescriptor, Scheme, Tensor, TensorContext, TensorShape,
};
use learn_goldy_common::init_tracing;

// ANCHOR: saxpy
#[goldy::compute(workgroup_size = [64, 1, 1])]
fn saxpy(x: &[f32], y: &mut [f32], a: f32) {
    let i = goldy::gpu::global_id().x;
    if i < y.len() {
        y[i] = a * x[i] + y[i];
    }
}
// ANCHOR_END: saxpy

fn main() -> anyhow::Result<()> {
    init_tracing();
    let instance = Instance::new()?;
    let runtime = instance
        .request_adapter(&RequestAdapterOptions::default())?
        .request_runtime(&RuntimeDescriptor::default())?;
    let ctx = runtime.create_context()?;

    let x = runtime.acquire_buffer_with_data(&[1.0f32, 2.0, 3.0, 4.0], BufferKind::Scattered)?;
    let y = runtime.acquire_buffer_with_data(&[10.0f32, 20.0, 30.0, 40.0], BufferKind::Scattered)?;
    let kernel = saxpy::Kernel::prepare(&runtime)?;

    let mut scheme = Scheme::new(&ctx);
    kernel.record(&mut scheme, "saxpy", &x, &y, 2.0).over_1d(4);

    // ANCHOR: tensor
    let mut tensors = TensorContext::new(&runtime)?;
    let a = Tensor::from_f32(&runtime, TensorShape::vector(4), &[1.0, 2.0, 3.0, 4.0])?;
    let b = Tensor::from_f32(&runtime, TensorShape::vector(1), &[10.0])?;
    let c = tensors.recorder(&mut scheme).add("add", a.view(), b.view())?;
    // ANCHOR_END: tensor

    let mut submission = scheme.submit()?;
    let y_out = (&mut submission >> &*y).take::<f32>()?;
    let c_out = (&mut submission >> &**c.buffer()).take::<f32>()?;
    println!("saxpy y = {:?}", &y_out[..]);
    println!("tensor add = {:?}", &c_out[..]);
    assert!((y_out[0] - 12.0).abs() < 1e-5);
    assert!((c_out[0] - 11.0).abs() < 1e-5);
    Ok(())
}
