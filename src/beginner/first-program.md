# Your first Goldy program

**Crate:** `tutorial01-add`

Goal: run a GPU kernel and print the result. This is the whole shape. Later
chapters name the pieces; they do not change it.

The kernel is **Rust**, compiled ahead of time to Goldy's compute dialect.
It is not a string of Slang, and it is not CUDA `<<<>>>`.

```rust
{{#include ../../code/tutorial01-add/src/main.rs:kernel}}
```

`global_id().x` is the thread index. `y.len()` is the parcel length. `&[f32]`
is a read; `&mut [f32]` is a read-write. The macro records those facts so you
do not write descriptor bindings.

Then the host program, in full:

```rust
{{#include ../../code/tutorial01-add/src/main.rs:program}}
```

Read it top to bottom:

1. `Instance` / `request_runtime` — open a GPU.
2. `create_context` — a submission timeline on that GPU.
3. `acquire_buffer_with_data` — two parcels, seeded from host slices.
4. `add::Kernel::prepare` — compile the kernel once.
5. `Scheme::new` + `kernel.record` + `.over_1d(4)` — say what to run.
6. `submit` then `(&mut submission >> &*y).take::<f32>()` — wait and read `y`.

You do not yet need a picture of that recording. Run it first.

## Run

```bash
cd code
cargo run -p tutorial01-add
```

Prints `y = [11.0, 22.0, 33.0, 44.0]`.

## Challenge

Change the kernel to `y[i] = x[i] * y[i]`. Do you re-prepare, re-record, or
only re-submit? (The function body is compiled in `prepare`. Changing it
is a rebuild.)

## Next

[The scheme](./scheme.md) — names for what you just wrote, then the same
shape on a window.
