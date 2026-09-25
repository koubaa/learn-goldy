# Composing dispatches

**Crate:** `tutorial20-fused-kernel`

Goal: run two kernels as one dispatch without rewriting either of them.

Every dispatch boundary costs something. The device finishes one grid before
it starts the next, and an intermediate buffer is stored by one kernel only
to be loaded again by the next. **Kernel fusion** removes the boundary when
doing so cannot change any parcel's final contents.

Start with two ordinary kernels. Each is independently meaningful:

```rust
{{#include ../../code/tutorial20-fused-kernel/src/main.rs:kernels}}
```

`goldy::gpu::Scattered<f32>` is a write-only buffer parameter
(`NodeAccess::Write`), where `&mut [f32]` would be read-write.

## Unfused

```rust
{{#include ../../code/tutorial20-fused-kernel/src/main.rs:unfused}}
```

`invoke(args..)` is the value form of `record`. The grid method
(`over_1d`) turns it into an `Invocation`: a dispatch you can hold, inspect
and record later. `Invocation::record` records it as its own node, so this
scheme has two dispatches. `set_automatic_fusion(false)` keeps the scheme
from fusing them behind your back (next chapter). It is off by default, and
`GOLDY_FUSION=1` turns it on for every scheme that never calls it.

## Fused

```rust
{{#include ../../code/tutorial20-fused-kernel/src/main.rs:fused}}
```

`FusedKernel::prepare` checks that the invocations may share one grid,
generates one compute entry, and compiles it. `record` appends **one**
dispatch node.

<img src="../figures/fused-kernel.svg" alt="scale then bias as two dispatches, then as one fused dispatch" />

Compare the two schemes. The parcels and the host takes are the same. The
fused node's claims are the union of its stages' claims: `T` is written by
`scale` and read by `bias`, so the fused dispatch read-writes it.

Nothing is elided. `T` is still an external parameter and a real binding,
and it ends in exactly the state the unfused pair leaves it in. The crate
asserts this for both `T` and `Y`. Keeping every parcel store is what makes
this first tier of fusion safe for any buffer: the host may take `T`, and
another scheme may read it.

## What the fused entry looks like

```rust
{{#include ../../code/tutorial20-fused-kernel/src/main.rs:inspect}}
```

```text
fused param 0: k0_input Some(Read)
fused param 1: k0_output Some(ReadWrite) (forwarded)
fused param 2: k0_count None
fused param 3: k0_factor None
fused param 4: k1_output Some(Write)
fused param 5: k1_count None
fused param 6: k1_bias None
```

`bias`'s `input` is the same parcel as `scale`'s `output`, so it binds once.
That is a correctness rule, not an optimization. A separate read-only
binding would not be coherent with a write to the same buffer inside one
dispatch. The generated Slang, trimmed:

```slang
void goldy_fused_0_scale(BufRO<float> input, Scattered<float> output, uint count, float factor,
                         inout float _goldy_fwd1, inout bool _goldy_fwd1_ok, ThreadId _goldy_gid) {
    uint i = _goldy_gid.x;
    if ((i < count)) {
        _goldy_fwd1 = (input[i] * factor);
        _goldy_fwd1_ok = true;
        output[i] = _goldy_fwd1;
    }
}

void goldy_fused_1_bias(Scattered<float> input, Scattered<float> output, uint count, float bias,
                        inout float _goldy_fwd1, inout bool _goldy_fwd1_ok, ThreadId _goldy_gid) {
    uint i = _goldy_gid.x;
    if ((i < count)) {
        if ((!_goldy_fwd1_ok)) {
            _goldy_fwd1 = input[i];
            _goldy_fwd1_ok = true;
        }
        output[i] = (_goldy_fwd1 + bias);
    }
}

[goldy_compute]
[numthreads(64, 1, 1)]
void cs_main(BufRO<float> k0_input, Scattered<float> k0_output, uint k0_count, float k0_factor,
             Scattered<float> k1_output, uint k1_count, float k1_bias, ThreadId _goldy_gid) {
    float _goldy_fwd1 = 0.0;
    bool _goldy_fwd1_ok = false;
    goldy_fused_0_scale(k0_input, k0_output, k0_count, k0_factor, _goldy_fwd1, _goldy_fwd1_ok, _goldy_gid);
    goldy_fused_1_bias(k0_output, k1_output, k1_count, k1_bias, _goldy_fwd1, _goldy_fwd1_ok, _goldy_gid);
}
```

Three things to notice:

- **Each stage is a helper function.** A `return` or a local in one stage
  cannot leak into the next, so neither kernel had to be written with fusion
  in mind. There is no fusion annotation. Fusibility is proven from the
  kernels' retained definitions, their arguments and their grids.
- **Value forwarding.** `scale` still stores `output[i]`, but it also keeps
  the value in `_goldy_fwd1`. `bias` reads the register instead of reloading
  `T`. The `_ok` flag records that the register equals the parcel element,
  so any load the rewriter leaves alone is still correct.
  `FusedKernel::prepare_conservative` builds the same composition with every
  load kept.
- **One set of scalars.** Every stage keeps its own scalar slots. A fused
  dispatch is an ordinary specialization site: stable scalars get baked in,
  and changing one demotes the node to the universal fused program. It never
  splits back into its stages. `FusedKernel::scalar_slot(stage, "bias")`
  finds the fused slot for `set_node_param`.

## When fusion says no

Removing a dispatch boundary also removes the guarantee that the whole first
grid finished before the second began. Fusion is only legal when no thread
depends on another thread's result. Here is a kernel that breaks that rule:

```rust
{{#include ../../code/tutorial20-fused-kernel/src/main.rs:shift}}
```

```rust
{{#include ../../code/tutorial20-fused-kernel/src/main.rs:reject}}
```

```text
rejected: stage 1 (`shift`) accesses `input`, which crosses stages, at an index other than its own global id
```

`prepare` returns `FusionError::Rejected` with a `FusionRejection` reason,
and you record the invocations separately instead. The reasons you will meet
most often:

| Rejection | Cause |
|-----------|-------|
| `NonLocalDependence` | A parcel one stage writes is accessed by another stage at an index other than `global_id()` |
| `WorkgroupSize` / `Grid` | The stages disagree on workgroup size or grid |
| `GridRank` | The grid is more than one row deep, but the stages share elements by `global_id().x` alone |
| `OpaqueDefinition` | A stage is hand-written Slang, which keeps no structured definition |
| `PartialAlias` | Two different arguments overlap and one of them is written |
| `ResourceLimit` / `ScalarLimit` / `WorkgroupMemory` | The fused entry would exceed 16 resources, 8 scalars or 16 KiB of workgroup memory |

A hand-written Slang kernel, like the one in
[the same kernel in Slang](../compute/first-compute.md), is opaque to
composition today. Only Rust kernels keep the structured definition that
composition reads.

## Run

```bash
cargo run -p tutorial20-fused-kernel
```

Prints the fused parameters, the generated Slang, `t` and `y`, and the
rejection.

## Challenge

Give `bias` a workgroup size of `[128, 1, 1]` and predict the rejection
before running. Then change it back and record `bias` over half the grid
(`over_1d(N / 2)`).

## Next

[Automatic fusion](./automatic.md)
