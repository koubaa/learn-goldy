//! Chapter 14 — Two schemes, one ledger: writer then reader on the same context.

use goldy::{
    BufferKind, ComputePipeline, Instance, NodeAccess, RequestAdapterOptions, RuntimeDescriptor, Scheme, ShaderModule,
};
use learn_goldy_common::init_tracing;

const FILL: &str = r#"
import goldy_exp;
[goldy_compute]
[numthreads(64, 1, 1)]
void cs_main(Scattered<uint> data, ThreadId id) {
    if (id.x < goldy_buf_len(data)) { data[id.x] = 7u; }
}
"#;

const SCALE: &str = r#"
import goldy_exp;
[goldy_compute]
[numthreads(64, 1, 1)]
void cs_main(Scattered<uint> data, ThreadId id) {
    if (id.x < goldy_buf_len(data)) { data[id.x] = data[id.x] * 10u; }
}
"#;

fn main() -> anyhow::Result<()> {
    init_tracing();
    let instance = Instance::new()?;
    let device = instance
        .request_adapter(&RequestAdapterOptions::default())?
        .request_runtime(&RuntimeDescriptor::default())?;
    let ctx = device.create_context()?;
    const N: usize = 32;
    let buf = device.acquire_buffer_with_data(&[0u32; N], BufferKind::Scattered)?;
    let fill = ComputePipeline::new(&device, &ShaderModule::from_slang(&device, FILL)?)?;
    let scale = ComputePipeline::new(&device, &ShaderModule::from_slang(&device, SCALE)?)?;

    // ANCHOR: writer
    let mut writer = Scheme::new(&ctx);
    writer
        .node("fill", &fill)
        .with_parcel(&buf, NodeAccess::Overwrite)
        .dispatch(1, 1, 1);
    writer.submit()?;
    // ANCHOR_END: writer

    // ANCHOR: reader
    let mut reader = Scheme::new(&ctx);
    reader
        .node("scale", &scale)
        .with_parcel(&buf, NodeAccess::ReadWrite)
        .dispatch(1, 1, 1);
    let mut submission = reader.submit()?;
    let view = (&mut submission >> &*buf).take::<u32>()?;
    // ANCHOR_END: reader

    let out: &[u32] = &view;
    println!("ledger result[0] = {} (want 70)", out[0]);
    assert_eq!(out[0], 70);
    Ok(())
}
