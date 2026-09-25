# Installation

## Requirements

- Rust stable
- A GPU Goldy supports (Vulkan 1.4+, DX12, or Metal Tier 2+)
- This book next to a `goldy` checkout:

```
kob3/
  goldy/          # the runtime
  learn-goldy/    # this book
```

Chapter crates depend on it with:

```toml
goldy = { path = "../../goldy", features = ["examples"] }
```

## Run a chapter

```bash
cd code
cargo run -p tutorial01-add
```

Goldy picks a backend per platform (DX12 on Windows, Vulkan on Linux, Metal on
macOS). Override with `GOLDY_BACKEND=vulkan` (or `dx12`, `metal`, `cpu`).

Slang is embedded in the Goldy crate. You do not install a shader compiler.
Chapter 1 does not write Slang at all: the first kernel is Rust.

## What chapter 1 proves

A Rust `#[goldy::compute]` kernel, two parcels, one submit, a host `take`.
That is a Goldy program.

```rust
{{#include ../code/tutorial01-add/src/main.rs:kernel}}
```

## Next

[Your first Goldy program](./beginner/first-program.md)
