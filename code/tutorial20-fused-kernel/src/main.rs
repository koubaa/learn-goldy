//! Chapter 20 — two dispatches composed into one with `FusedKernel`.

use goldy::{BufferKind, FusedKernel, FusionError, Instance, RequestAdapterOptions, RuntimeDescriptor, Scheme};
use learn_goldy_common::init_tracing;

// ANCHOR: kernels
#[goldy::compute(workgroup_size = [64, 1, 1])]
fn scale(input: &[f32], output: goldy::gpu::Scattered<f32>, count: u32, factor: f32) {
    let i = goldy::gpu::global_id().x;
    if i < count {
        output[i] = input[i] * factor;
    }
}

#[goldy::compute(workgroup_size = [64, 1, 1])]
fn bias(input: &[f32], output: goldy::gpu::Scattered<f32>, count: u32, bias: f32) {
    let i = goldy::gpu::global_id().x;
    if i < count {
        output[i] = input[i] + bias;
    }
}
// ANCHOR_END: kernels

// ANCHOR: shift
#[goldy::compute(workgroup_size = [64, 1, 1])]
fn shift(input: &[f32], output: goldy::gpu::Scattered<f32>, count: u32) {
    let i = goldy::gpu::global_id().x;
    if i + 1 < count {
        output[i] = input[i + 1];
    }
}
// ANCHOR_END: shift

const N: u32 = 8;

fn main() -> anyhow::Result<()> {
    init_tracing();
    let instance = Instance::new()?;
    let runtime = instance
        .request_adapter(&RequestAdapterOptions::default())?
        .request_runtime(&RuntimeDescriptor::default())?;
    let ctx = runtime.create_context()?;

    let input: Vec<f32> = (0..N).map(|i| i as f32).collect();
    let zeros = vec![0.0f32; N as usize];
    let x = runtime.acquire_buffer_with_data(&input, BufferKind::Scattered)?;
    let scale = scale::Kernel::prepare(&runtime)?;
    let bias = bias::Kernel::prepare(&runtime)?;

    // ANCHOR: unfused
    let t = runtime.acquire_buffer_with_data(&zeros, BufferKind::Scattered)?;
    let y = runtime.acquire_buffer_with_data(&zeros, BufferKind::Scattered)?;
    let mut scheme = Scheme::new(&ctx);
    scheme.set_automatic_fusion(false);
    scale.invoke(&x, &t, N, 2.0).over_1d(N).record(&mut scheme, "scale")?;
    bias.invoke(&t, &y, N, 1.0).over_1d(N).record(&mut scheme, "bias")?;
    // ANCHOR_END: unfused
    let mut submission = scheme.submit()?;
    let t_unfused = (&mut submission >> &*t).take::<f32>()?.to_vec();
    let y_unfused = (&mut submission >> &*y).take::<f32>()?.to_vec();
    drop(submission);

    // ANCHOR: fused
    let t = runtime.acquire_buffer_with_data(&zeros, BufferKind::Scattered)?;
    let y = runtime.acquire_buffer_with_data(&zeros, BufferKind::Scattered)?;
    let stages = [
        scale.invoke(&x, &t, N, 2.0).over_1d(N),
        bias.invoke(&t, &y, N, 1.0).over_1d(N),
    ];
    let fused = FusedKernel::prepare(&runtime, &stages)?;
    let mut scheme = Scheme::new(&ctx);
    scheme.set_automatic_fusion(false);
    fused.record(&mut scheme, "scale+bias", &stages)?;
    // ANCHOR_END: fused

    // ANCHOR: inspect
    let definition = fused.definition();
    for (j, param) in definition.params.iter().enumerate() {
        let forwarded = if definition.forwarded.contains(&j) {
            " (forwarded)"
        } else {
            ""
        };
        println!("fused param {j}: {} {:?}{forwarded}", param.name, param.access);
    }
    println!("{}", fused.def().source.canonical_slang);
    // ANCHOR_END: inspect

    let mut submission = scheme.submit()?;
    let t_fused = (&mut submission >> &*t).take::<f32>()?.to_vec();
    let y_fused = (&mut submission >> &*y).take::<f32>()?.to_vec();
    drop(submission);
    println!("t = {t_fused:?}");
    println!("y = {y_fused:?}");
    assert_eq!(t_fused, t_unfused, "the intermediate is still stored");
    assert_eq!(y_fused, y_unfused);

    // ANCHOR: reject
    let shift = shift::Kernel::prepare(&runtime)?;
    let neighbour = [
        scale.invoke(&x, &t, N, 2.0).over_1d(N),
        shift.invoke(&t, &y, N).over_1d(N),
    ];
    match FusedKernel::prepare(&runtime, &neighbour) {
        Err(FusionError::Rejected(reason)) => println!("rejected: {reason}"),
        Err(e) => return Err(e.into()),
        Ok(_) => anyhow::bail!("a neighbour read must not fuse"),
    }
    // ANCHOR_END: reject
    Ok(())
}
