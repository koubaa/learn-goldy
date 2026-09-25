# Shipped vs Designed

Do not design against a sentence in the spec that Goldy has not implemented.

| Concept | Goldy 0.3 (`benchmark`) |
|---------|-------------------------|
| Scheme, parcels, claims | **Shipped** |
| Surface + memory exchanges | **Shipped** (`>> take` for present) |
| Compute-to-surface | **Shipped** |
| Retained replay | **Shipped** |
| CPU dispatches | **Shipped** (full drain) |
| Rust `#[goldy::compute]` | **Shipped** (this book's first kernel); still evolving |
| Tensor layer | **Shipped** (`tensor` feature, on by default); still evolving |
| `FusedKernel` composition, value forwarding | **Shipped** |
| Automatic kernel fusion | **Shipped**, off by default (`set_automatic_fusion`, `GOLDY_FUSION=1`) |
| Scheme-local temporaries | **Shipped** for buffers; tensor temporaries not yet |
| Semantic fusion of tensor operations | **Shipped** for f32 values over whole buffers; matrix-unit schedules on CUDA only |
| Reduction-order and real-algebra rewrites | **Designed** |
| Yielding scripts / `$yield` | Young / designed-complete in docs |
| Per-draw scheme nodes | **Designed** |
| Scheme fusion / split (whole schemes, not kernels) | **Designed** |
| Defragmentation | **Designed** |
| Encoder exchange (figure 23) | **Designed** |
| WASI host, pre-2020 backend | **Speculative** |

Goldy's deliberate narrowings: refuses ill-formed schemes, Slang-only
scripts, one queue, 2020+ hardware, raster grain = framebuffer epoch.

The figures in this book are **Shipped** unless labelled otherwise.
`23-exchange-seq-encoder.svg` is the Designed exception.

When Goldy grows a finer raster gate or a real encoder exchange, the
notation already has a place for them: un-fuse the deck, or add an egress
triangle whose foreign circle outlives `consume`.
