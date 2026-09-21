# Rust compute kernels and tensors

**Crate:** `tutorial19-kernels`

Goal: two experimental surfaces on this Goldy branch.

**Rust kernels** — a restricted GPU dialect lowered AOT to `[goldy_compute]`
Slang. Not CUDA `<<<>>>`, not a second runtime compiler.

```rust
{{#include ../../code/tutorial19-kernels/src/main.rs:saxpy}}
```

`prepare` compiles once. `record` appends scheme topology. `.over_1d(n)`
sets the grid.

**Tensor algebra** — dense ops over parcels (`tensor` feature, default).
No autograd, no `nn.Module`. Views are lenses; they do not mint a new
ownership identity.

```rust
{{#include ../../code/tutorial19-kernels/src/main.rs:tensor}}
```

Keep `TensorContext` alive as long as recorded schemes exist. Host I/O is
still `(&mut submission >> &*buf).take::<f32>()`.

## Run

```bash
cargo run -p tutorial19-kernels
```

## Challenge

Replace `add` with `mul` and a scalar. Then read Goldy's tensor chapter for
what the layer **refuses** to own (RoPE, attention, optimizers).

## Next

[The machine in one page](../fondaco/machine.md)
