//! Chapter 16 — The chapter 1 shape in Slang: double a buffer, take the result.

use goldy::{
    BufferKind, ComputePipeline, Instance, NodeAccess, RequestAdapterOptions, RuntimeDescriptor, Scheme, ShaderModule,
};
use learn_goldy_common::init_tracing;

// ANCHOR: shader
const DOUBLE: &str = r#"
import goldy_exp;

[goldy_compute]
[numthreads(64, 1, 1)]
void cs_main(Scattered<uint> data, ThreadId id) {
    if (id.x < goldy_buf_len(data)) {
        data[id.x] = data[id.x] * 2u;
    }
}
"#;
// ANCHOR_END: shader

fn main() -> anyhow::Result<()> {
    init_tracing();
    let instance = Instance::new()?;
    let device = instance
        .request_adapter(&RequestAdapterOptions::default())?
        .request_runtime(&RuntimeDescriptor::default())?;
    let ctx = device.create_context()?;

    let input: Vec<u32> = (0..64).collect();
    let data = device.acquire_buffer_with_data(&input, BufferKind::Scattered)?;
    let pipeline = ComputePipeline::new(&device, &ShaderModule::from_slang(&device, DOUBLE)?)?;

    // ANCHOR: scheme
    let mut scheme = Scheme::new(&ctx);
    scheme
        .node("double", &pipeline)
        .with_parcel(&data, NodeAccess::ReadWrite)
        .dispatch(1, 1, 1);
    let mut submission = scheme.submit()?;
    let view = (&mut submission >> &*data).take::<u32>()?;
    // ANCHOR_END: scheme

    let out: Vec<u32> = view.to_vec();
    println!("out[0..8] = {:?}", &out[..8]);
    assert_eq!(out[3], 6);
    Ok(())
}
