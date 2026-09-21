# Dependencies and the window

**Crate:** `tutorial01-window`

Goal: a winit window and a Goldy `Instance`. No pixels yet — that is the next
chapter, once we have a scheme.

## Cargo

The workspace already depends on Goldy with the `examples` feature (it pulls
winit). Each chapter crate looks like:

```toml
[dependencies]
learn-goldy-common.workspace = true
goldy.workspace = true
anyhow.workspace = true
winit.workspace = true
```

## GPU first

```rust
{{#include ../../code/tutorial01-window/src/main.rs:gpu}}
```

`Instance` discovers adapters. `request_adapter` picks one.
`request_runtime` is the old "device" — on this branch the type is
[`Runtime`](https://docs.rs/goldy/latest/goldy/struct.Runtime.html). A
`Context` (next chapter) is a submission timeline on that runtime.

## Window

The rest of `main.rs` is a winit `ApplicationHandler`: create a hidden
window in `resumed`, print adapters, then show it. Escape or close exits.
`learn_goldy_common` hides the "reveal after first frame" helper used from
chapter 2 on.

## Run

```bash
cargo run -p tutorial01-window
```

You should see adapter names in the terminal and an empty window.

## Challenge

Print `adapter.capabilities()` and note `preferred_surface_format`. Chapter 2
will use whatever `SurfaceExchange` reports rather than guessing.

## Next

[The scheme and the surface](./scheme.md)
