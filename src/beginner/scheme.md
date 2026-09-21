# The scheme and the surface

**Crate:** `tutorial02-scheme`

Goal: fill the window with a solid color. The work is a **scheme**: one
render-pass node that clears, plus a **surface exchange** that presents.

<img src="../figures/04-checkerboard.svg" alt="Clear + present scheme" />

(The stock checkerboard figure adds a sampled texture `A`. This chapter is
the same shape with no `A` — only inaugural target `B` / `C` and an egress.)

## Instance, runtime, context

```rust
{{#include ../../code/tutorial02-scheme/src/main.rs:init}}
```

`create_context` opens the ledger this scheme will submit on.

## Record once

```rust
{{#include ../../code/tutorial02-scheme/src/main.rs:record}}
```

`TargetLoad::Clear` is **private-inaugural**: exclusive write, no dependence
on prior contents. `bind_render_target` is not a dispatch. It records a
relationship with the compositor. The triangle on the scheme edge in the
figure is that relationship.

Headless capture uses `copy_to_texture` into a `COPY_SRC` texture, then
`(&mut submission >> &**readback).take_bytes()?`. That is a host read claim
on the parcel, not a bound withdraw exchange.

## Submit every frame

```rust
{{#include ../../code/tutorial02-scheme/src/main.rs:submit}}
```

On this branch, consuming a present claim is

```rust
(&mut submission >> &present).take()?;
```

The explicit `&mut` is required by the operator. Host readback uses the
same grammar on a parcel: `(&mut submission >> &*data).take::<T>()?`.

From here on, `learn_goldy_common::run_scene` owns the winit loop. Resize
**re-records** the scheme (new lease, new exchange bind). Data changes do
not — that is chapter 4 and 8.

## Run

```bash
cargo run -p tutorial02-scheme
```

A teal-blue window. Escape to exit.

<img src="../img/tutorial02.png" alt="Chapter 2 headless capture" />

## Challenge

Change the clear color. Do you need to re-record, or is this crate
re-recording only on resize? (It bakes the color into `TargetLoad`, so a
live change would require a new record.)

## Next

[Buffers, parcels, and claims](./parcels.md)
