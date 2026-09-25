# CPU dispatches and yielding scripts

**Crate:** `tutorial18-cpu`

Goal: a scheme node whose body is a Rust function. Same parcels, same
access declarations, host execution.

```rust
{{#include ../../code/tutorial18-cpu/src/main.rs:cpu}}
```

The runtime stages device parcels around a fence: read copies in, write
copies out. `Overwrite` skips the download. A CPU node is a **full pipeline
drain**. Use it to migrate a host loop into a scheme one function at a
time, then replace the node with a compute dispatch without touching
neighbors.

## Yielding scripts

A `$yield` is a **petition** at a dispatch boundary (GPUs cannot pause a
wave). The scheme still sees one node; the runtime runs prologue then
continuations. Status: implemented behind the yield pipeline — treat it as
younger than `cpu_node`. Sketch from the Goldy book:

```slang
[goldy_petition(Result = BufRO<uint>)]
struct Fetch { uint key; };

[goldy_compute]
[numthreads(64, 1, 1)]
void cs_main(Scattered<uint> data, ThreadId tid) {
    $yield(cs_resume, Fetch { data[tid.x] }, St { tid.x, 0 });
    return;
}
```

The mailbox is runtime-owned, not a merchant parcel. See
[yielding-scripts](https://github.com/koubaa/goldy/blob/benchmark/docs/src/programming-model/yielding-scripts.md)
in Goldy.

## Run

```bash
cargo run -p tutorial18-cpu
```

## Challenge

Rewrite `integrate` as a `#[goldy::compute]` kernel like the one in
[chapter 1](../beginner/first-program.md) and keep the claims identical.

## Next

[Tensors and views](../fusion/tensors.md)
