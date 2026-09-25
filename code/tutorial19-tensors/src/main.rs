//! Chapter 19 — tensors: shapes and views over buffer parcels.

use goldy::{Instance, RequestAdapterOptions, RuntimeDescriptor, Scheme, Tensor, TensorKernels, TensorShape};
use learn_goldy_common::init_tracing;

fn main() -> anyhow::Result<()> {
    init_tracing();
    let instance = Instance::new()?;
    let runtime = instance
        .request_adapter(&RequestAdapterOptions::default())?
        .request_runtime(&RuntimeDescriptor::default())?;
    let ctx = runtime.create_context()?;

    // ANCHOR: tensors
    // A is 2 x 3, row-major: [[1, 2, 3], [4, 5, 6]].
    let a = Tensor::from_f32(&runtime, TensorShape::matrix(2, 3), &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
    let x = Tensor::from_f32(&runtime, TensorShape::vector(3), &[1.0, 0.0, -1.0])?;
    let b = Tensor::from_f32(&runtime, TensorShape::vector(1), &[10.0])?;
    // ANCHOR_END: tensors

    // ANCHOR: views
    let at = a.view().transpose()?;
    println!("A^T shape {:?}, contiguous: {}", at.shape().dims(), at.is_contiguous());
    let row = a.view().narrow(0, 1, 1)?;
    println!("row 1 of A starts at element {}", row.storage_offset());
    // ANCHOR_END: views

    // ANCHOR: record
    let kernels = TensorKernels::new(&runtime)?;
    let mut scheme = Scheme::new(&ctx);
    let mut rec = kernels.recorder(&mut scheme);
    let y = rec.matmul("project", a.view(), x.view())?;
    rec.add_into("shift", y.view(), b.view(), y.view())?;
    let z = rec.matmul("project_t", at, y.view())?;
    let s = rec.sum("total", z.view(), 0)?;
    drop(kernels);
    // ANCHOR_END: record

    // ANCHOR: take
    let mut submission = scheme.submit()?;
    let z_out = (&mut submission >> z.buffer()).take::<f32>()?;
    let s_out = (&mut submission >> s.buffer()).take::<f32>()?;
    // ANCHOR_END: take
    println!("z = {:?}", &z_out[..]);
    println!("s = {:?} (shape {:?})", &s_out[..], s.shape().dims());
    assert_eq!(&z_out[..], &[40.0, 56.0, 72.0]);
    assert_eq!(s_out[0], 168.0);
    Ok(())
}
