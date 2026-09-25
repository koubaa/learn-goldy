//! Chapter 21 — automatic fusion of a retained scheme.

use goldy::{BufferKind, FusionRegionStatus, Instance, RequestAdapterOptions, RuntimeDescriptor, Scheme};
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

#[goldy::compute(workgroup_size = [64, 1, 1])]
fn shift(input: &[f32], output: goldy::gpu::Scattered<f32>, count: u32) {
    let i = goldy::gpu::global_id().x;
    if i + 1 < count {
        output[i] = input[i + 1];
    }
}

const N: u32 = 8;
/// User slot of `bias`'s `bias` scalar: `count` is slot 0.
const BIAS_SLOT: usize = 1;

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
    let t = runtime.acquire_buffer_with_data(&zeros, BufferKind::Scattered)?;
    let y = runtime.acquire_buffer_with_data(&zeros, BufferKind::Scattered)?;
    let w = runtime.acquire_buffer_with_data(&zeros, BufferKind::Scattered)?;
    let scale = scale::Kernel::prepare(&runtime)?;
    let bias = bias::Kernel::prepare(&runtime)?;
    let shift = shift::Kernel::prepare(&runtime)?;

    // ANCHOR: record
    let mut scheme = Scheme::new(&ctx);
    scheme.set_automatic_fusion(true);
    scale.invoke(&x, &t, N, 2.0).over_1d(N).record(&mut scheme, "scale")?;
    let bias_node = bias
        .invoke(&t, &y, N, 1.0)
        .over_1d(N)
        .record(&mut scheme, "bias")?
        .node();
    let frames = settle_fusion(&mut scheme)?;
    println!("settled after {frames} submits");
    print_fusion_report(&scheme);
    // ANCHOR_END: record
    let region = &scheme.fusion_report().regions[0];
    assert_eq!(region.status, FusionRegionStatus::Promoted);
    assert_eq!(region.nodes.len(), 2);

    // ANCHOR: param
    scheme.set_node_param(bias_node, BIAS_SLOT, 4.0f32.to_bits())?;
    let mut submission = scheme.submit()?;
    let y_out = (&mut submission >> &*y).take::<f32>()?.to_vec();
    drop(submission);
    println!("y = {y_out:?}");
    assert_eq!(scheme.fusion_report().regions[0].status, FusionRegionStatus::Promoted);
    // ANCHOR_END: param
    let want: Vec<f32> = input.iter().map(|v| v * 2.0 + 4.0).collect();
    assert_eq!(y_out, want);

    // ANCHOR: shift
    shift.invoke(&y, &w, N).over_1d(N).record(&mut scheme, "shift")?;
    settle_fusion(&mut scheme)?;
    print_fusion_report(&scheme);
    // ANCHOR_END: shift
    let report = scheme.fusion_report();
    assert_eq!(report.regions.len(), 1);
    assert_eq!(report.regions[0].status, FusionRegionStatus::Promoted);
    assert_eq!(report.rejected.len(), 1);

    let stats = scheme.replay_stats();
    println!(
        "promotions {}, fallbacks {}, compile failures {}",
        stats.fusion_promotions, stats.fusion_fallbacks, stats.fusion_compile_failures
    );
    let mut submission = scheme.submit()?;
    let w_out = (&mut submission >> &*w).take::<f32>()?.to_vec();
    println!("w = {w_out:?}");
    assert_eq!(&w_out[..N as usize - 1], &want[1..]);
    Ok(())
}
