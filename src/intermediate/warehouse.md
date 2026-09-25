# Leases, the transient pool, and the warehouse

**Crate:** `tutorial15-warehouse`

Goal: see the two pools. Retained parcels live across dispatches (flat
warehouse). Transient / leased memory is managed with the dispatch (tilted
region; the crease is the frontier).

This crate leases a color target and a scratch buffer. The Ekrano warehouse
stills (`13-ekrano-vram-grow.svg`) belong to
[A real frame — Ekrano](../fondaco/ekrano.md), not to this clear pass.

```rust
{{#include ../../code/tutorial15-warehouse/src/main.rs:lease}}
```

- `Context::lease_render_target` — tenancy for this scheme, interned on first
  use.
- `acquire_transient_buffer` / `return_transient_buffer` — epoch-gated
  recycle. Do not poll a timeline to decide reuse; return it and let the
  pool wait.

Budget is on **committed** bytes (`BudgetPolicy` / `VramAllocator`).
Resident bytes are an OS fact.

## Run

```bash
cargo run -p tutorial15-warehouse
```

<img src="../img/tutorial15.png" alt="Chapter 15 headless capture" />

## Challenge

Comment out `return_transient_buffer` and run under a tiny loop of
re-inits. Watch committed growth. Put the return back.

## Next

[The same kernel in Slang](../compute/first-compute.md) or
[A real frame — Ekrano](../fondaco/ekrano.md).
