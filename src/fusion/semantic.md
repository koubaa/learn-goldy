# Semantic fusion of tensor operations

**Crate:** `tutorial23-semantic-fusion`

Goal: fuse dispatches whose grids do **not** agree, by fusing what they
compute instead of how their kernels are written.

Composition places kernel bodies side by side, so the stages must already
share a grid and each thread may only use its own elements. A matrix product
does not fit. The stdlib product reduces each output row with a group of
32 threads, while an element-wise add uses one thread per element. No
argument mapping makes those two grids the same.

Tensor operations do not need their kernel bodies to be composed, because
the scheme knows what they compute. Each `TensorRecorder` operation and each
`Scheme::matmul` records a **typed operation** beside its node: element-wise,
a reduction along one axis, or a contraction. The planner composes a run of
them in index notation, simplifies it with laws of tensor algebra, chooses a
schedule for the device, and synthesizes one kernel.

## The program

```rust
{{#include ../../code/tutorial23-semantic-fusion/src/main.rs:record}}
```

The crate records this twice, into a fusing scheme and an unfused one, over
identical tensors:

```rust
{{#include ../../code/tutorial23-semantic-fusion/src/main.rs:twin}}
```

## The report

```rust
{{#include ../../code/tutorial23-semantic-fusion/src/main.rs:report}}
```

```text
region [project + residual + clamp + halve]: Semantic, Promoted, forwarded 3, elided 0
schedule: Some(Lanes { lanes: 32, subgroup: true })
cost: Some(FusionCost { fused_ns: 1890, unfused_ns: 6481 })
contraction p2[i0] = sum{s1<48 by 32x2}(p0[i0, s1] * p1[s1])
output p4[i0] = p3[i0] + p2[i0]
output p5[i0] = max(p3[i0] + p2[i0], scalar) * scalar
```

<img src="../figures/semantic-fusion.svg" alt="Matrix product and three tensor operations recorded as four nodes, executed as one synthesized kernel" />

Read the **structure** lines from the top. Operands are named `p{n}` by the
parcel they bind: `p0` is `A`, `p1` is `X`, `p2` is `Y`, `p3` is `R`, `p4` is
`S`, `p5` is the output.

- `contraction p2[i0] = sum{s1<48 by 32x2}(…)` is the product. `by 32x2`
  is the association order of the stdlib product's reduction: 32 lanes with
  two accumulators each. The fused kernel reproduces it exactly.
- `output p4[i0] = p3[i0] + p2[i0]` is `residual`.
- `output p5[i0] = max(p3[i0] + p2[i0], scalar) * scalar` is `clamp` and
  `halve` after **substitution**. The planner replaced the read of `S` with
  its definition and folded the in-place halving into the same term. The two
  `scalar`s are the recorded `0.0` and `0.5`, bound as scalar parameters of
  the fused kernel.

`Y`, `S` and the output are all outputs you can take, so all three are still
stored. Substituting an output keeps its definition. That is value
forwarding again, in algebraic form. Only a scheme temporary could disappear.

The **schedule** says how the kernel maps onto the device. `Lanes` gives each
output element a group of 32 threads, which is the product's own shape, and
the element-wise terms run on the lanes' result before the store.
`subgroup: true` means the lanes exchange partial sums through subgroup
reads instead of workgroup memory, because this device reports a fixed
32-wide subgroup (`RuntimeCapabilities::subgroup_width`). The schedules are:

| Schedule | Mapping |
|----------|---------|
| `Threads` | One thread per output element; every reduction serial |
| `Lanes { lanes, subgroup }` | A lane group per element, reducing in the recorded association |
| `Matrix` | One subgroup per 16x16 output tile on matrix units (CUDA, and only under a relaxed contraction precision) |

## Exact by construction

```rust
{{#include ../../code/tutorial23-semantic-fusion/src/main.rs:compare}}
```

The fused and unfused schemes agree **byte for byte**. The laws the planner
applies are graded by what they preserve:

- **Exact** laws are always allowed: substitution, removing dead
  temporaries, hoisting invariant subterms, merging sibling reductions, and
  composing storage maps. Each reduction keeps its terms in its own order.
- **Reduction-order** laws, which reassociate a sum, are not applied.
- **Real-algebra** laws, such as distributing a factor over a sum, are
  never applied by default.

So a fused result matches the unfused sequence whenever it reproduces the
unfused reductions' schedules, as it does here. One caveat: a synthesized
term can put a multiply next to an add from another operation, and a backend
compiler may contract the two into a fused multiply-add that the unfused
sequence never forms.

**Contraction precision** is a separate, scheme-wide policy.
`ContractionPrecision::Exact`, the default, keeps every product on f32 lanes.
`scheme.set_contraction_precision(ContractionPrecision::F16Factors)` allows
a schedule to round each factor to f16 and accumulate in f32 on matrix
units. It changes values, not just association, which is why you have to
ask for it.

## When fusion costs more

Semantic fusion can **recompute** a producer inside its consumer instead of
storing it. That is not always a win. The last part of the crate sums the
rows of a matrix and feeds the sums to a product:

```rust
{{#include ../../code/tutorial23-semantic-fusion/src/main.rs:cost}}
```

```text
row sums of a 48 x 4 matrix, then a product:
region [row_sums + project]: Semantic, Promoted, forwarded 1, elided 0
row sums of a 48 x 1024 matrix, then a product:
rejected [row_sums + project]: the fused kernel is estimated at 287212 ns, the dispatches it replaces at 98431 ns
```

Fused, every lane of every output row sums its own elements of the row sums.
With rows 4 wide that is cheaper than a second dispatch. With rows 1024 wide
the recomputation costs far more than the dispatch it saves.

The planner prices every candidate with a `FusionCostModel`:

```text
time = dispatch + max(bytes / bandwidth,
                      serial steps * step time + dependent loads * load time,
                      work / scalar rate,
                      matrix multiply-adds / matrix rate)
```

It keeps the prefix of a run that saves the most estimated time. A run that
saves none gets `FusionRejection::Cost`. A product a native library runs
faster, such as cuBLAS at large shapes, stays with the library for the same
reason. The default model describes a discrete desktop GPU.
`Scheme::set_fusion_cost_model` replaces it and replans. `FusionRegion::cost`
shows the estimate the planner chose; the first region above expects
1.9 µs fused against 6.5 µs unfused.

## Rust kernels join semantic runs too

A Rust kernel whose body is `let i = global_id().x;` followed by
`if i < n { … }`, storing f32 expressions of whole-buffer elements at `i`,
**lifts** into index notation when it is recorded next to a tensor
operation. It can then fuse with a matrix product as its epilogue. An `f32`
scalar stays a scalar parameter. The integer bound `n` becomes the extent,
so changing it with `set_node_param` replans the region.

## Run

```bash
cargo run -p tutorial23-semantic-fusion
```

## Challenge

Make `residual` write into `R` in place (`add_into` with `R` as both input
and output). Then run it. The fused and unfused schemes now disagree.
Before reading any fusion code, work out why. Hint: count how many submits
each scheme makes before the comparison.

## Next

[The machine in one page](../fondaco/machine.md)
