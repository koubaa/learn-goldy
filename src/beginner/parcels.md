# Buffers, parcels, and claims

**Crate:** `tutorial03-parcels`

Goal: a colored triangle. The new idea is a **parcel**: a stable identity
for bytes the runtime holds in trust, claimed by a dispatch.

<img src="../figures/01-scratch-satellites.svg" alt="Write then read" />

Two dispatches that share parcel `A` get an edge because the second claim
is a read of a prior write. You never call `add_edge`.

<img src="../figures/06-serialized.svg" alt="Two private claims serialize" />

Two `ReadWrite` claims on the same parcel are legal. They serialize. That
is not an ill-formed scheme.

## Acquire a vertex parcel

```rust
{{#include ../../code/tutorial03-parcels/src/main.rs:vertices}}
```

`BufferKind::Scattered` is the access pattern the shader will use (any-thread
read/write storage). Categories are checked against the Slang signature at
record time.

## Record claims

```rust
{{#include ../../code/tutorial03-parcels/src/main.rs:record}}
```

`with_parcel(..., NodeAccess::Read)` is a **public** claim. The pass also
claims the color target as inaugural via `TargetLoad::Clear`. `set_vertex_buffer`
names the same parcel the claim already declared; the ledger would be a lie
without `with_parcel`.

The shader is Goldy's built-in `VERTEX_COLOR_2D` (`[goldy_vertex]` /
`[goldy_fragment]`). Bindless slots are backend-private.

## Run

```bash
cargo run -p tutorial03-parcels
```

<img src="../img/tutorial03.png" alt="Chapter 3 headless capture" />

## Challenge

Bind the vertex buffer as `NodeAccess::ReadWrite` and predict whether anything
on screen changes (it should not — the shader only reads) and whether a later
compute write of that buffer would now serialize after the pass.

## Next

[Uniforms via the deposit exchange](./uniforms.md)
