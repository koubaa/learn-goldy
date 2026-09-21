# Readback: the withdraw exchange

**Crate:** `tutorial12-readback`

Goal: observe parcel bytes on the host. Withdraw is egress: a foreign
artifact (a `Vec<u8>`) derived from letter `A`, not `A` itself.

<img src="../figures/11-readback.svg" alt="Fill then withdraw" />

<img src="../figures/21-exchange-seq-withdraw.svg" alt="Withdraw across two submits" />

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

There is no `bind_withdraw` on the scheme. Settlement waits until `data` has
no later GPU writer. Dropping a `PendingHostRead` without `take` is a no-op.
`HostView` holds a public CPU claim until it is dropped.

Surface present (figure 22) uses the same operator with a `Transaction`.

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
