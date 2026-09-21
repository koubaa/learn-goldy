//! Chapter 18 — CPU dispatch (host virtual main) plus a yielding-script sketch.

use goldy::{BufferKind, Instance, NodeAccess, RequestAdapterOptions, RuntimeDescriptor, Scheme};
use learn_goldy_common::init_tracing;

fn main() -> anyhow::Result<()> {
    init_tracing();
    let instance = Instance::new()?;
    let device = instance
        .request_adapter(&RequestAdapterOptions::default())?
        .request_runtime(&RuntimeDescriptor::default())?;
    let ctx = device.create_context()?;

    let velocities = device.acquire_buffer_with_data(&[1.0f32, 2.0, 3.0, 4.0], BufferKind::Scattered)?;
    let positions = device.acquire_buffer_with_data(&[0.0f32; 4], BufferKind::Scattered)?;
    let dt = 0.5f32;

    // ANCHOR: cpu
    let mut scheme = Scheme::new(&ctx);
    scheme
        .cpu_node("integrate")
        .with_parcel(&velocities, NodeAccess::Read)
        .with_parcel(&positions, NodeAccess::ReadWrite)
        .with_param(dt.to_bits())
        .dispatch(|vel: &[f32], pos: &mut [f32], dt: f32| {
            for (p, v) in pos.iter_mut().zip(vel) {
                *p += v * dt;
            }
        })?;
    let mut submission = scheme.submit()?;
    let view = (&mut submission >> &*positions).take::<f32>()?;
    // ANCHOR_END: cpu

    let out: &[f32] = &view;
    println!("positions after CPU integrate: {:?}", out);
    assert!((out[0] - 0.5).abs() < 1e-5);
    Ok(())
}
