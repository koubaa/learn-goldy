//! Chapter 22 — scheme-local temporaries that fusion may keep in registers.

use goldy::{BufferKind, Instance, RequestAdapterOptions, RuntimeDescriptor, Scheme};
use learn_goldy_common::{init_tracing, print_fusion_report, settle_fusion};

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
    let want: Vec<f32> = input.iter().map(|v| (v * 2.0 + 1.0) * 3.0 + 1.0).collect();

    // ANCHOR: buffers
    let a = runtime.acquire_buffer_with_data(&zeros, BufferKind::Scattered)?;
    let b = runtime.acquire_buffer_with_data(&zeros, BufferKind::Scattered)?;
    let c = runtime.acquire_buffer_with_data(&zeros, BufferKind::Scattered)?;
    let y = runtime.acquire_buffer_with_data(&zeros, BufferKind::Scattered)?;
    let mut scheme = Scheme::new(&ctx);
    scheme.set_automatic_fusion(true);
    scale.invoke(&x, &a, N, 2.0).over_1d(N).record(&mut scheme, "double")?;
    bias.invoke(&a, &b, N, 1.0).over_1d(N).record(&mut scheme, "inc")?;
    scale.invoke(&b, &c, N, 3.0).over_1d(N).record(&mut scheme, "triple")?;
    bias.invoke(&c, &y, N, 1.0)
        .over_1d(N)
        .record(&mut scheme, "inc_again")?;
    settle_fusion(&mut scheme)?;
    print_fusion_report(&scheme);
    // ANCHOR_END: buffers
    let region = &scheme.fusion_report().regions[0];
    assert_eq!((region.forwarded, region.elided), (3, 0));
    let mut submission = scheme.submit()?;
    assert_eq!((&mut submission >> &*y).take::<f32>()?.to_vec(), want);
    drop(submission);

    // ANCHOR: temporaries
    let y = runtime.acquire_buffer_with_data(&zeros, BufferKind::Scattered)?;
    let mut scheme = Scheme::new(&ctx);
    scheme.set_automatic_fusion(true);
    let a = scheme.temporary_buffer::<f32>(N as usize)?;
    let b = scheme.temporary_buffer::<f32>(N as usize)?;
    let c = scheme.temporary_buffer::<f32>(N as usize)?;
    scale.invoke(&x, &a, N, 2.0).over_1d(N).record(&mut scheme, "double")?;
    bias.invoke(&a, &b, N, 1.0).over_1d(N).record(&mut scheme, "inc")?;
    scale.invoke(&b, &c, N, 3.0).over_1d(N).record(&mut scheme, "triple")?;
    bias.invoke(&c, &y, N, 1.0)
        .over_1d(N)
        .record(&mut scheme, "inc_again")?;
    settle_fusion(&mut scheme)?;
    print_fusion_report(&scheme);
    // ANCHOR_END: temporaries
    let region = &scheme.fusion_report().regions[0];
    assert_eq!((region.forwarded, region.elided), (3, 3));

    let mut submission = scheme.submit()?;
    let y_out = (&mut submission >> &*y).take::<f32>()?.to_vec();
    println!("y = {y_out:?}");
    assert_eq!(y_out, want);
    Ok(())
}
