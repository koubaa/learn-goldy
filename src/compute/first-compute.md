# The same kernel in Slang

**Crate:** `tutorial16-compute`

Goal: the chapter 1 shape, written as a Slang compute shader instead of
`#[goldy::compute]`. Same runtime, context, parcel, scheme, submit, take.

Chapter 1's kernel was Rust. This is the other surface: a `[goldy_compute]`
entry you compile with `ShaderModule::from_slang` and dispatch through
`ComputePipeline`. Use it when you already have Slang, or when the Rust
dialect cannot express the shader yet.

```slang
{{#include ../../code/tutorial16-compute/src/main.rs:shader}}
```

`Scattered<uint>` is read-write storage. You must say `NodeAccess` at the
call site; the Rust kernel inferred it from `&mut [T]`.

```rust
{{#include ../../code/tutorial16-compute/src/main.rs:scheme}}
```

Record, submit, then `(&mut submission >> &*data).take::<u32>()?`. The node
is `ReadWrite` because the shader reads `data[i]` before doubling it. Result
is `2 * index`.

## Run

```bash
cargo run -p tutorial16-compute
```

## Challenge

Rewrite this as `#[goldy::compute]` like chapter 1. The Slang `Scattered<uint>`
parameter becomes `&mut [u32]`.

## Next

[Copies, clears, and indirect dispatch](./ops.md)
