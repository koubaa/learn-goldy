# Your first compute scheme

**Crate:** `tutorial16-compute`

Goal: a headless kernel. No window, no render pass.

```slang
{{#include ../../code/tutorial16-compute/src/main.rs:shader}}
```

`Scattered<uint>` is read-write storage. `ThreadId` is
`SV_DispatchThreadID`. `goldy_buf_len` is the parcel length (not portable
on every backend — prefer an explicit count in production shaders).

```rust
{{#include ../../code/tutorial16-compute/src/main.rs:scheme}}
```

Record, submit, then `(&mut submission >> &data).take::<u32>()?`. The result is `2 * index`.

## Run

```bash
cargo run -p tutorial16-compute
```

## Challenge

Split into two parcels (src `BufRO`, dst `Scattered`) and a `NodeAccess::Read`
/ `Write` pair. Draw the graph (it is figure `01` again).

## Next

[Copies, clears, and indirect dispatch](./ops.md)
