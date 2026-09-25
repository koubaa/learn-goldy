# The scheme

You already ran a complete program. This chapter names what it recorded,
then uses the same shape to paint a window.

**Crate:** `tutorial02-scheme` (window + clear). The add kernel is still
`tutorial01-add`.

## What you recorded

Chapter 1 compiled a Rust kernel and asked Goldy to run it:

```rust
{{#include ../../code/tutorial01-add/src/main.rs:program}}
```

That `Scheme` is a set of **dispatches** plus **claims** on **parcels**.
`x` and `y` are parcels: stable identities for bytes the runtime holds in
trust. `kernel.record(..., "add", &x, &y)` is one dispatch named `add`.
The `&[f32]` / `&mut [f32]` signature is the claim: public read of `X`,
private read-write of `Y`.

You never call `add_edge`. If a later dispatch needed `Y`, Goldy would
infer a wait from those claims.

Host observation is not a dispatch. `(&mut submission >> &*y).take::<f32>()`
settles a public CPU claim and returns a `HostView` — a foreign artifact,
not a VRAM letter.

Now the picture of **that** program, not a generic graph:

<img src="../figures/add.svg" alt="Add kernel scheme: public X, private Y, take Y" />

Left column is the recording. Right column is derived. Glyph colors are
claims; letters are identity. See [Figure conventions](../figure-conventions.md)
after you can read this one.

## A scheme that paints a window

Same runtime, context, scheme, submit, take. The new work is a **render
pass** that clears a color target, and a **surface exchange** that presents
it.

```rust
{{#include ../../code/tutorial02-scheme/src/main.rs:init}}
```

`create_context` is the ledger this scheme will submit on.

```rust
{{#include ../../code/tutorial02-scheme/src/main.rs:record}}
```

`TargetLoad::Clear` is **private-inaugural**: exclusive write, no dependence
on prior contents. `bind_render_target` is not a dispatch. It records a
relationship with the compositor. Headless capture copies to a `COPY_SRC`
texture and takes bytes with the same `>> take` grammar.

<img src="../figures/clear-present.svg" alt="Clear pass and present of C" />

One inaugural target `C`. No sampled texture. The egress triangle is the
surface relationship; `take()` presents.

```rust
{{#include ../../code/tutorial02-scheme/src/main.rs:submit}}
```

Present is `(&mut submission >> &present).take()?`. From here on,
`learn_goldy_common::run_scene` owns the winit loop. Resize re-records
(new lease, new exchange bind). Data changes do not — chapters 4 and 8.

## Run

```bash
cargo run -p tutorial02-scheme
```

A teal-blue window. Escape to exit.

<img src="../img/tutorial02.png" alt="Chapter 2 headless capture" />

## Challenge

Change the clear color. This crate bakes the color into `TargetLoad`, so a
live change requires a new record. Contrast with chapter 1: changing `y`'s
bytes is a new `acquire` (or a later deposit), not a new kernel.

## Next

[Buffers, parcels, and claims](./parcels.md) — a vertex parcel and a draw.
