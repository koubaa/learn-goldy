# Compute to surface

**Crate:** `tutorial11-compute-to-surface`

Goal: write pixels from compute **directly** into the drawable. No
`RenderPipeline`, no vertex buffer.

<img src="../figures/07-compute-to-surface.svg" alt="Compute writes B, surface withdraws B" />

`SurfaceExchange::bind_destination` returns a `PresentLease` plus a
`Transaction`. The node claims that lease as `DirectSpatial` output.

This chapter uses a **Rust compute kernel** (branch feature) that lowers to
the same `[goldy_compute]` path:

```rust
{{#include ../../code/tutorial11-compute-to-surface/src/main.rs:kernel}}
```

```rust
{{#include ../../code/tutorial11-compute-to-surface/src/main.rs:record}}
```

Headless capture binds the same kernel to a readback texture and withdraws.
Windowed path presents with `(&mut submission >> &present).take()?`.

Uniforms still go through a deposit on a tiny upload scheme.

## Run

```bash
cargo run -p tutorial11-compute-to-surface
```

<img src="../img/tutorial11.png" alt="Chapter 11 headless capture" />

## Challenge

Reimplement `plasma` as Slang (`DirectSpatial<float4>`) and `ComputePipeline::new`.
The scheme recording should be the only line that changes.

## Next

[Readback: the withdraw exchange](./readback.md)
