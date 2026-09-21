# Compute meets graphics

**Crate:** `tutorial09-particles`

Goal: one scheme, two nodes. Compute updates a particle parcel; a render
pass reads it and egresses a surface.

<img src="../figures/02-particles-satellites.svg" alt="Particles satellites layout" />

<img src="../figures/03-particles-bipartite.svg" alt="Same graph, bipartite layout" />

<img src="../figures/08-particles-ports.svg" alt="Same graph with exchange ports" />

Three layouts, one derived edge set: `update_particles` (private on `B`,
public on `A`) precedes `particles` (public on both, inaugural target `C`).
Layout is presentation. The claims are the invariant.

```rust
{{#include ../../code/tutorial09-particles/src/main.rs:record}}
```

`params` (`A`) is deposited every frame (chapter 4). `particles` (`B`) stays
device-side. The render cluster claims `B` Read — after the compute node's
ReadWrite, so there is a gate between them.

## Run

```bash
cargo run -p tutorial09-particles
```

<img src="../img/tutorial09.png" alt="Chapter 9 headless capture" />

## Challenge

Swap the two nodes in recording order (render, then compute). Predict the
derived graph: the runtime still serializes on `B`. Recording order is not
execution order.

## Next

[Ping-pong and inaugural claims](./life.md)
