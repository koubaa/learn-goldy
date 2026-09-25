# Buffers, parcels, and claims

**Crate:** `tutorial03-parcels`

Goal: a colored triangle. The new parcel is a vertex buffer claimed **Read**
by one render-pass node. You already claimed buffers in chapter 1 (`X`, `Y`);
this is the same idea on a draw.

<img src="../figures/triangle.svg" alt="Triangle pass: read V, inaugural C, present C" />

`V` is public on the draw. `C` is inaugural on the attachment rail. The
shader is Goldy's built-in `VERTEX_COLOR_2D`.

## Acquire a vertex parcel

```rust
{{#include ../../code/tutorial03-parcels/src/main.rs:vertices}}
```

`BufferKind::Scattered` is the access pattern the shader will use.
Categories are checked against the Slang signature at record time.

## Record claims

```rust
{{#include ../../code/tutorial03-parcels/src/main.rs:record}}
```

`with_parcel(..., NodeAccess::Read)` is a **public** claim. The pass also
claims the color target as inaugural via `TargetLoad::Clear`.
`set_vertex_buffer` names the same parcel the claim already declared; the
ledger would be a lie without `with_parcel`.

## Run

```bash
cargo run -p tutorial03-parcels
```

<img src="../img/tutorial03.png" alt="Chapter 3 headless capture" />

## Challenge

Bind the vertex buffer as `NodeAccess::ReadWrite` and predict whether
anything on screen changes (it should not — the shader only reads) and
whether a later compute write of that buffer would now serialize after
the pass.

## Next

[Uniforms via the deposit exchange](./uniforms.md)
