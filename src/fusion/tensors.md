# Tensors and views

**Crate:** `tutorial19-tensors`

Goal: record dense array math into an ordinary scheme without writing a
kernel. A **tensor** is a buffer parcel plus layout metadata (shape,
strides, offset). The tensor layer ships with Goldy's `tensor` feature, which
is on by default.

```rust
{{#include ../../code/tutorial19-tensors/src/main.rs:tensors}}
```

`Tensor::from_f32` acquires a buffer and uploads the data, just like
`acquire_buffer_with_data` in [chapter 1](../beginner/first-program.md).
Ranks 0 to 4 are supported, with `F32`, `U32` and `I32` elements.

## Views are lenses

```rust
{{#include ../../code/tutorial19-tensors/src/main.rs:views}}
```

`transpose`, `narrow`, `reshape`, `permute` and `broadcast_to` return a
`TensorView`. A view never mints a new parcel. `A^T` above is parcel `A`
with its strides swapped, and `narrow` only moves the offset. When a view is
bound, it claims a byte envelope of its parent, so the hazard analysis still
sees overlapping views of one buffer.

The program prints:

```text
A^T shape [3, 2], contiguous: false
row 1 of A starts at element 3
```

## Recording

```rust
{{#include ../../code/tutorial19-tensors/src/main.rs:record}}
```

`TensorKernels::new` prepares the portable tensor kernels once.
`recorder(&mut scheme)` borrows the kernels and the scheme, and each call
appends nodes to the scheme. It does not run anything. The kernels object only
needs to live while you record, which is why the crate drops it before
submitting.

- `matmul` of a matrix and a vector records a semantic matrix product through
  `Scheme::matmul`. The backend picks the implementation on the first submit.
  `project_t` passes the transposed view straight in; Goldy turns the strides
  into a transpose flag, so no copy is made.
- `add_into` writes into storage you already own, here `y` itself. Allocating
  forms such as `add`, `sum` and `matmul` return a new packed tensor.
  `B` has shape `[1]` and broadcasts across `Y`.
- `sum(view, axis)` reduces one axis and drops it, so `S` has shape `[]`.

<img src="../figures/tensors.svg" alt="project, shift, project_t and total as four dispatches" />

Each tensor operation is one node with ordinary claims. The derived
graph is the one you would get from four hand-written kernels. The figure
leaves out the small layout parcel each tensor dispatch binds. The scheme
owns it, it is read-only, and it is not something you manage.

Host reads are the same `take` you have used since chapter 1. `Tensor::buffer`
gives you the parcel:

```rust
{{#include ../../code/tutorial19-tensors/src/main.rs:take}}
```

## Tensor parameters in your own kernels

Rust kernels can also take tensors. `goldy::gpu::Tensor<T>`,
`TensorMut<T>` and `TensorWrite<T>` bind a view and index it logically:
`view[i]` applies the offset and strides, and `view.len()` is the view's
element count. A `#[tensor(shape = [rows, cols])]` annotation on a parameter
is checked by `record` before anything is added to the scheme:

```rust,ignore
#[goldy::compute(workgroup_size = [64, 1, 1])]
fn scale_rows(
    #[tensor(shape = [rows, cols])] src: goldy::gpu::Tensor<f32>,
    #[tensor(shape = [rows])] factor: goldy::gpu::Tensor<f32>,
    #[tensor(shape = [rows, cols])] dst: goldy::gpu::TensorWrite<f32>,
) { /* ... */ }
```

Plain `&[T]` stays the physical escape hatch: `buf[i]` is an element of the
parent buffer.

## Run

```bash
cargo run -p tutorial19-tensors
```

Prints `z = [40.0, 56.0, 72.0]` and `s = [168.0] (shape [])`.

## Challenge

Replace the transposed view with `rec.contiguous("copy_t", at)?` and take
the product of the copy. Before running it, predict how the figure changes.
You should get one more dispatch, and one more parcel that it overwrites.

## Next

[Composing dispatches](./fused-kernel.md)
