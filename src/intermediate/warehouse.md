# Leases, the transient pool, and the warehouse

**Crate:** `tutorial15-warehouse`

Goal: see the two pools. Retained parcels live across dispatches (flat
warehouse). Transient / leased memory is managed with the dispatch (tilted
region; the crease is the frontier).

<img src="../figures/13-ekrano-vram-grow.svg" alt="VRAM stills and blurs" />

A **still** during a dispatch shows letters only on current owners. A
**blur** over a frame carries every letter that appeared. Ekrano allocates
the blur: it preallocates scratch and parks it so cells do not bounce
through the pool while `buffer_sizes` matches. A mismatch releases the set;
J can land in the span I abandoned.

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

[Your first compute scheme](../compute/first-compute.md) or
[A real frame — Ekrano](../fondaco/ekrano.md).
