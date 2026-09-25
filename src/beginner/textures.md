# Textures and samplers

**Crate:** `tutorial05-textures`

Goal: sample an `Interpolated` texture with a `Filter` (sampler). Categories
again: the hardware that filters is not the hardware that scatters.

<img src="../figures/textured-quad.svg" alt="textured_quad pass: read V and T, inaugural C" />

The shader names resources as parameters. Goldy binds them by **pipeline
name**, not by slot index:

```slang
[goldy_fragment]
float4 fs_main(Interpolated<float4> tex, Filter smp, FullscreenVarying input) : SV_Target {
    return tex.Sample(smp, input.uv);
}
```

## Create

```rust
{{#include ../../code/tutorial05-textures/src/main.rs:texture}}
```

`TextureKind::Interpolated` plus `SamplerDesc`. Initial pixels are a CPU
checkerboard passed to `acquire_texture`.

## Record

```rust
{{#include ../../code/tutorial05-textures/src/main.rs:record}}
```

`ShaderBinding::read("tex", …)` and `ShaderBinding::sampler("smp", …)` must
match the Slang names. The vertex parcel is still a `with_parcel` claim.

## Run

```bash
cargo run -p tutorial05-textures
```

<img src="../img/tutorial05.png" alt="Chapter 5 headless capture" />

## Challenge

Switch `TextureKind` to `Direct` and read the error. Direct spatial textures
are UAV-style; sampling wants interpolated.

## Next

[Instancing](./instancing.md)
