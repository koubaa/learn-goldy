# Automatic fusion

**Crate:** `tutorial21-auto-fusion`

Goal: record dispatches one by one, as in every chapter so far, and let a
retained scheme fuse them itself.

`FusedKernel` needs you to know the stages in advance. A scheme that you
submit every frame already knows them. With automatic fusion on, it matches
runs of adjacent Rust-kernel dispatches, admits them with the same rules as
the last chapter, and compiles the fused pipelines on worker threads.

```rust
{{#include ../../code/tutorial21-auto-fusion/src/main.rs:record}}
```

```text
settled after 3 submits
region [scale + bias]: Composed, Promoted, forwarded 1, elided 0
```

## Recorded graph and execution plan

The scheme never rewrites what you recorded. It derives a separate
**execution plan** and submits that instead:

1. Submit 1 runs the recorded graph and establishes the structure. A
   scheme you submit once compiles nothing.
2. Submit 2 finds the structure unchanged, matches regions, and starts
   compiling them. It still runs the recorded graph.
3. The first submit after a compile has finished promotes the plan in one
   re-record. From then on the plan replays like any retained scheme.

The recorded dispatches keep producing correct results the whole time, so
fusion is never on the critical path. `settle_fusion` is a small helper in
the book's common crate that submits until nothing is left compiling:

```rust
{{#include ../../code/common/src/lib.rs:settle}}
```

A real application does not need it. It just keeps submitting frames, and the
plan promotes when it is ready.

`Scheme::fusion_report()` lists each region with its recorded `NodeId`s and
labels, its tier (`Composed` here, meaning kernel bodies placed in one
entry), its fused `KernelId`, and its status: `Compiling`, `Promoted`, or
`Failed(reason)`. A region whose compile fails stays unfused. `ReplayStats`
counts `fusion_promotions`, `fusion_fallbacks` and
`fusion_compile_failures`.

## Changing a scalar keeps the plan

```rust
{{#include ../../code/tutorial21-auto-fusion/src/main.rs:param}}
```

`bias_node` is the **recorded** node. `set_node_param` on a constituent
writes the recorded graph and the fused dispatch, so the new bias applies on
the next submit and the plan stays promoted. The program prints
`y = [4.0, 6.0, …, 18.0]`, which is `2x + 4`.

## Recording drops the plan, briefly

```rust
{{#include ../../code/tutorial21-auto-fusion/src/main.rs:shift}}
```

```text
region [scale + bias]: Composed, Promoted, forwarded 1, elided 0
rejected [scale + bias + shift]: stage 2 (`shift`) accesses `input`, which crosses stages, at an index other than its own global id
promotions 2, fallbacks 1, compile failures 0
```

Recording a node is a structural change. The scheme drops the plan before it
touches the recorded graph and runs the recorded graph on the next submit.
Once the structure settles, the plan comes back. `scale + bias` comes from
the scheme's compile cache, so it promotes without compiling again. Matching
is greedy over record order, and `shift` ends the run with the same rejection
as in the last chapter.

<img src="../figures/auto-fusion.svg" alt="Recorded scale, bias, shift and the executed plan scale+bias then shift" />

The figure draws both graphs. The recorded graph is what `NodeId`s and
`set_node_param` address. The execution plan is what the device runs. Its
fused node binds one claim per distinct parcel.

## What automatic fusion does not do

- It only matches **adjacent** nodes in one group, so an unrelated node
  recorded in between ends the run.
- It never fuses present leases, deposits, samplers, indirect dispatches or
  hand-written Slang.
- It has no cost model for composed regions: every admissible run fuses.
  Tensor operations do get one; see
  [semantic fusion](./semantic.md).
- Rust kernels with tensor parameters do not compose yet. Tensor operations
  recorded through `TensorKernels` fuse through the semantic tier instead.

## Run

```bash
cargo run -p tutorial21-auto-fusion
```

## Challenge

Record `shift` **between** `scale` and `bias`, reading `x` instead of `y`.
Predict how many stages the region has before you run it. A neighbour read is
only a problem when another stage writes that parcel.

## Next

[Scheme-local temporaries](./temporaries.md)
