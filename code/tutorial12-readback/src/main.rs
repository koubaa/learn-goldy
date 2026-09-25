//! Chapter 12 — Withdraw exchange: observe parcel bytes on the host.

use goldy::{
    BufferKind, ComputePipeline, Instance, NodeAccess, RequestAdapterOptions, RuntimeDescriptor, Scheme, ShaderModule,
};
use learn_goldy_common::init_tracing;

const FILL: &str = r#"
import goldy_exp;
[goldy_compute]
[numthreads(64, 1, 1)]
void cs_main(Scattered<uint> data, ThreadId id) {
    if (id.x < goldy_buf_len(data)) {
        data[id.x] = id.x * 3u + 1u;
    }
}
"#;

fn main() -> anyhow::Result<()> {
    init_tracing();
    let instance = Instance::new()?;
    let device = instance
        .request_adapter(&RequestAdapterOptions::default())?
        .request_runtime(&RuntimeDescriptor::default())?;
    let ctx = device.create_context()?;

    const N: usize = 64;
    let data = device.acquire_buffer_with_data(&[0u32; N], BufferKind::Scattered)?;
    let shader = ShaderModule::from_slang(&device, FILL)?;
    let pipeline = ComputePipeline::new(&device, &shader)?;

    // ANCHOR: withdraw
    let mut scheme = Scheme::new(&ctx);
    scheme
        .node("fill", &pipeline)
        .with_parcel(&data, NodeAccess::Overwrite)
        .dispatch((N as u32).div_ceil(64), 1, 1);
    let mut submission = scheme.submit()?;
    let view = (&mut submission >> &*data).take::<u32>()?;
    // ANCHOR_END: withdraw

    let out: &[u32] = &view;
    println!("first eight: {:?}", &out[..8]);
    assert_eq!(out[0], 1);
    assert_eq!(out[7], 7 * 3 + 1);
    Ok(())
}
