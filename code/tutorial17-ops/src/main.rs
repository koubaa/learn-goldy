//! Chapter 17 — Non-shader dispatches: clear, copy, then a compute double.

use goldy::{
    BufferKind, ComputePipeline, Instance, NodeAccess, RequestAdapterOptions, RuntimeDescriptor, Scheme, ShaderModule,
};
use learn_goldy_common::init_tracing;

const DOUBLE: &str = r#"
import goldy_exp;
[goldy_compute]
[numthreads(64, 1, 1)]
void cs_main(Scattered<uint> data, ThreadId id) {
    if (id.x < goldy_buf_len(data)) { data[id.x] = data[id.x] * 2u; }
}
"#;

fn main() -> anyhow::Result<()> {
    init_tracing();
    let instance = Instance::new()?;
    let device = instance
        .request_adapter(&RequestAdapterOptions::default())?
        .request_runtime(&RuntimeDescriptor::default())?;
    let ctx = device.create_context()?;

    let src = device.acquire_buffer_with_data(&[1u32, 2, 3, 4, 5, 6, 7, 8], BufferKind::Scattered)?;
    let dst = device.acquire_buffer_with_data(&[0u32; 8], BufferKind::Scattered)?;
    let pipeline = ComputePipeline::new(&device, &ShaderModule::from_slang(&device, DOUBLE)?)?;

    // ANCHOR: ops
    let mut scheme = Scheme::new(&ctx);
    scheme.clear_parcel(&dst, 0, dst.byte_size())?;
    scheme.copy_buffer_parcel(&src, 0, &dst, 0, src.byte_size())?;
    scheme
        .node("double", &pipeline)
        .with_parcel(&dst, NodeAccess::ReadWrite)
        .dispatch(1, 1, 1);
    let mut submission = scheme.submit()?;
    let view = (&mut submission >> &*dst).take::<u32>()?;
    // ANCHOR_END: ops

    let out: &[u32] = &view;
    println!("copied then doubled: {:?}", out);
    assert_eq!(out, &[2, 4, 6, 8, 10, 12, 14, 16]);
    Ok(())
}
