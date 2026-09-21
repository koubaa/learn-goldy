# Ping-pong and inaugural claims

**Crate:** `tutorial10-life`

Goal: Conway's Game of Life with **two retained schemes** over one record
buffer (`"a"` / `"b"`).

<img src="../figures/05-game-of-life.svg" alt="AB and BA schemes" />

Orientation AB reads `a` (public) and **overwrites** `b` (inaugural). The
render pass discards the color target (also inaugural) and reads the field
just written. BA is the swap. Alternate which scheme you `submit`. Idle
redraws can skip submit; this crate steps every redraw.

```rust
{{#include ../../code/tutorial10-life/src/main.rs:record}}
```

`NodeAccess::Overwrite` is private-inaugural: no edge from the previous
owner of that field. If you changed it to `ReadWrite`, each orientation
would carry a false dependence on stale bytes you are about to replace.

The **ledger** (next chapters) still serializes AB against BA on the shared
parcels across submits. Well-formedness is per scheme; the ledger is
between them.

## Run

```bash
cargo run -p tutorial10-life
```

Gosper's glider gun on a 128² grid.

<img src="../img/tutorial10.png" alt="Chapter 10 headless capture" />

## Challenge

Change `Overwrite` to `ReadWrite` and argue what extra edge appears. Then
put it back.

## Next

[Compute to surface](./compute-to-surface.md)
