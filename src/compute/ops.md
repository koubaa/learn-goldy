# Copies, clears, and indirect dispatch

**Crate:** `tutorial17-ops`

Goal: dispatches that are not shaders. They still have claims and sit in
the same graph.

```rust
{{#include ../../code/tutorial17-ops/src/main.rs:ops}}
```

1. `clear_parcel` — inaugural-style write of zeros.
2. `copy_buffer_parcel` — public on src, write/overwrite on dst.
3. Compute doubles the destination.

Indirect dispatch (`dispatch_shape_parcel`) is the same idea with a
`DispatchShape` parcel producing the grid. See
`scheme_compute_dispatch_indirect` in Goldy's compute tests. The shape
parcel is a claim like any other: the consumer waits for the producer.

## Run

```bash
cargo run -p tutorial17-ops
```

Expect `[2, 4, 6, 8, 10, 12, 14, 16]`.

## Challenge

Clear only the last four `u32`s after the copy (`offset` / `size` in bytes)
and explain the claims: partial clear is `Write`, not `Overwrite`.

## Next

[CPU dispatches and yielding scripts](./cpu.md)
