# Readback

**Crate:** `tutorial12-readback`

Goal: observe parcel bytes on the host. You already did this in chapter 1
with `take::<f32>()`. Here the producer is a Slang fill, and the figures
spell the scheduling.

<img src="../figures/11-readback.svg" alt="Fill then host take of A" />

<img src="../figures/21-exchange-seq-withdraw.svg" alt="Host take across two submits" />

<img src="../figures/22-exchange-seq-surface.svg" alt="Surface copy sequence" />

The scheduling arrow leaves the **dispatch**, not the parcel glyph. Settlement
is legal once `A` has no later writer — a scheduling fact.

```rust
{{#include ../../code/tutorial12-readback/src/main.rs:withdraw}}
```

On this branch, host observation is the same `>> take` grammar as present:

```rust
let mut submission = scheme.submit()?;
let view = (&mut submission >> &*data).take::<u32>()?;
```

There is no `bind_withdraw` on the scheme. Dropping a `PendingHostRead`
without `take` is a no-op. `HostView` holds a public CPU claim until it is
dropped.

## Run

```bash
cargo run -p tutorial12-readback
```

Prints the first eight filled `u32`s.

## Challenge

`take` after a later GPU write on the same parcel. The runtime still waits
for the producer — host read is not "read whatever is there now."

## Next

[Pipelined frames](./pipeline.md)
