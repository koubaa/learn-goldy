# Scheme-local temporaries

**Crate:** `tutorial22-temporaries`

Goal: tell the scheme which intermediates nobody else will ever look at, so
that fusion can stop storing them.

Fusion so far keeps every store. That is the only safe choice for a
`Buffer`: the host may take it, another scheme may read it, and it keeps its
contents across submissions. Goldy does not guess otherwise just because a
buffer has one reader in this scheme. You make that choice when you declare
the intermediate.

## Buffers: forwarded, still stored

The first scheme chains four dispatches through three ordinary buffers:

```rust
{{#include ../../code/tutorial22-temporaries/src/main.rs:buffers}}
```

```text
region [double + inc + triple + inc_again]: Composed, Promoted, forwarded 3, elided 0
```

One dispatch, with each intermediate forwarded in a register. `a`, `b` and
`c` are still written to memory.

## Temporaries: forwarded, never stored

```rust
{{#include ../../code/tutorial22-temporaries/src/main.rs:temporaries}}
```

```text
region [double + inc + triple + inc_again]: Composed, Promoted, forwarded 3, elided 3
```

`Scheme::temporary_buffer::<f32>(len)` declares a **temporary**. It binds
anywhere a buffer argument does. Its contract is different:

- Its contents are undefined when each submission starts, so the first
  access in a submission must write every element that is later read.
- It cannot be observed after a submission ends. You cannot take it, bind it
  on another scheme, bind it from a yielding script, or bind it in a child
  passed to `include`.
- Declaring one allocates nothing. Storage comes from the context's transient
  pool at the first submit that needs it, and goes back when the structure
  stops needing it or the scheme drops.

<img src="../figures/temporaries.svg" alt="Four dispatches over temporaries a, b, c, fused into one dispatch that binds only X and Y" />

The dotted rings mark temporaries. Until the plan promotes, the recorded
graph runs and the temporaries need real storage. Temporaries of the same
size and element type whose lifetimes do not overlap share one buffer. Every
node that binds `a` comes before every node that binds `c`, so those two
share. Once the fused plan promotes, every use of `a`, `b` and `c` is inside
one region. The fused dispatch keeps them in registers, binds no storage for
them, and the scheme returns their pool buffers.

## When a temporary stays stored

A temporary is elided only when **every** node that binds it is inside one
fused region, and its formals are only accessed element by element. Any of
these keeps its storage:

- a neighbour read outside the region, as with `shift` in the last chapter;
- a `.len()` query on the parameter, which reads the binding's descriptor;
- an explicit `FusedKernel`, which is prepared without knowing the scheme it
  records into. It forwards temporaries but still stores them.

In every case the results are the same. Only the traffic changes.

## Run

```bash
cargo run -p tutorial22-temporaries
```

Prints `y = [4.0, 10.0, 16.0, …, 46.0]`, which is `(2x + 1) * 3 + 1`.

## Challenge

Change `inc` to use `if i < input.len()` instead of `if i < count`. Predict
`forwarded` and `elided` for the temporary scheme, then run it.

## Next

[Semantic fusion of tensor operations](./semantic.md)
