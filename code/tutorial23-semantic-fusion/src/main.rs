//! Chapter 23 — semantic fusion of recorded tensor operations.

use goldy::{Instance, RequestAdapterOptions, RuntimeDescriptor, Scheme, Tensor, TensorKernels, TensorShape};
use learn_goldy_common::{init_tracing, print_fusion_report, settle_fusion};

const ROWS: u32 = 64;
const COLS: u32 = 48;

/// Deterministic values in `[-1, 1)`.
fn data(seed: u32, n: u32) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let h = (i.wrapping_mul(2_654_435_761) ^ seed.wrapping_mul(40_503)).wrapping_mul(2_246_822_519);
            (h >> 8) as f32 / (1u32 << 23) as f32 - 1.0
        })
        .collect()
}

struct Inputs {
    a: Tensor,
    x: Tensor,
    r: Tensor,
    y: Tensor,
}

fn inputs(runtime: &goldy::Runtime) -> anyhow::Result<Inputs> {
    Ok(Inputs {
        a: Tensor::from_f32(runtime, TensorShape::matrix(ROWS, COLS), &data(1, ROWS * COLS))?,
        x: Tensor::from_f32(runtime, TensorShape::vector(COLS), &data(2, COLS))?,
        r: Tensor::from_f32(runtime, TensorShape::vector(ROWS), &data(3, ROWS))?,
        y: Tensor::from_f32(runtime, TensorShape::vector(ROWS), &vec![0.0; ROWS as usize])?,
    })
}

// ANCHOR: record
/// `y = A @ x`, `s = r + y`, then `out = max(s, 0) * 0.5` with the halving in place.
fn record(kernels: &TensorKernels, scheme: &mut Scheme, t: &Inputs) -> anyhow::Result<[Tensor; 2]> {
    let mut rec = kernels.recorder(scheme);
    rec.matmul_into("project", t.a.view(), t.x.view(), t.y.view())?;
    let s = rec.add("residual", t.r.view(), t.y.view())?;
    let out = rec.max_scalar("clamp", s.view(), 0.0)?;
    rec.mul_scalar_into("halve", out.view(), 0.5, out.view())?;
    Ok([s, out])
}
// ANCHOR_END: record

fn main() -> anyhow::Result<()> {
    init_tracing();
    let instance = Instance::new()?;
    let runtime = instance
        .request_adapter(&RequestAdapterOptions::default())?
        .request_runtime(&RuntimeDescriptor::default())?;
    let ctx = runtime.create_context()?;
    let kernels = TensorKernels::new(&runtime)?;

    // ANCHOR: twin
    let mut runs = Vec::new();
    for fusing in [true, false] {
        let t = inputs(&runtime)?;
        let mut scheme = Scheme::new(&ctx);
        scheme.set_automatic_fusion(fusing);
        let out = record(&kernels, &mut scheme, &t)?;
        settle_fusion(&mut scheme)?;
        runs.push((scheme, t, out));
    }
    // ANCHOR_END: twin

    // ANCHOR: report
    let fused = &runs[0].0;
    print_fusion_report(fused);
    let report = fused.fusion_report();
    if let Some(region) = report.regions.first() {
        println!("schedule: {:?}", region.schedule);
        println!("cost: {:?}", region.cost);
        print!("{}", region.structure.as_deref().unwrap_or(""));
    }
    // ANCHOR_END: report

    // ANCHOR: compare
    let mut parcels = Vec::new();
    for (scheme, t, [s, out]) in &mut runs {
        let mut submission = scheme.submit()?;
        let mut bytes = Vec::new();
        for tensor in [&t.y, &*s, &*out] {
            bytes.push((&mut submission >> tensor.buffer()).take::<u8>()?.to_vec());
        }
        parcels.push(bytes);
    }
    assert_eq!(parcels[0], parcels[1], "fused and unfused tensors match byte for byte");
    // ANCHOR_END: compare
    println!("every tensor matches the unfused scheme");

    for width in [4, 1024] {
        println!("row sums of a {COLS} x {width} matrix, then a product:");
        // ANCHOR: cost
        let w = Tensor::from_f32(&runtime, TensorShape::matrix(COLS, width), &data(4, COLS * width))?;
        let mut scheme = Scheme::new(&ctx);
        scheme.set_automatic_fusion(true);
        let mut rec = kernels.recorder(&mut scheme);
        let sums = rec.sum("row_sums", w.view(), 1)?;
        let p = rec.matmul("project", runs[0].1.a.view(), sums.view())?;
        settle_fusion(&mut scheme)?;
        print_fusion_report(&scheme);
        // ANCHOR_END: cost
        let fused = !scheme.fusion_report().regions.is_empty();
        assert_eq!(fused, width == 4, "a wide recomputed factor costs more than it saves");
        drop(p);
    }
    Ok(())
}
