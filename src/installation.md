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
cargo run -p tutorial01-window
```

Goldy picks a backend per platform (DX12 on Windows, Vulkan on Linux, Metal on
macOS). Override with `GOLDY_BACKEND=vulkan` (or `dx12`, `metal`, `cpu`).

Slang is embedded in the Goldy crate. You do not install a shader compiler.

## What chapter 1 proves

`Instance` enumerates adapters; `request_runtime` opens the GPU. There is no
scheme yet.

```rust
{{#include ../code/tutorial01-window/src/main.rs:gpu}}
```

## Next

[Dependencies and the window](./beginner/window.md) — the same init, plus winit.
