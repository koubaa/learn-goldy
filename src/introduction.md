<p align="center">
  <img src="assets/goldy.png" alt="Goldy" width="240">
</p>

# Learn Goldy

This book teaches [Goldy](https://github.com/koubaa/goldy) the way
[Learn Wgpu](https://sotrh.github.io/learn-wgpu/) teaches wgpu: one small crate
per chapter, each one runnable, each one adding one idea.

Goldy is a GPU runtime for the **Fondaco Machine**. You do not write descriptor
sets, image-layout transitions, or swapchain semaphores. You record a **scheme**
— dispatches plus claims on **parcels** — and the runtime derives the graph,
inserts hazards, and talks to Vulkan, DX12, or Metal.

| If you know this | Goldy says |
|------------------|------------|
| Command buffer / render graph | Scheme |
| Buffer / texture | Parcel (stable identity; backing may move) |
| Descriptor binding | `with_parcel` + a typed Slang parameter |
| Barrier | Derived from claims; you do not author it |
| Swapchain present / readback | Exchange (`SurfaceExchange`, `MemoryExchange`) |
| Fence wait | Settlement (`Submission`, `Claim`) |

The chapters path-depend on a sibling `goldy` checkout (`llama3-support` when
this book was written). APIs here match that branch — `Runtime` instead of
`Device`, present as `(&mut submission >> &present).take()?`.

## How to use the book

1. [Installation](./installation.md) — toolchain and `GOLDY_BACKEND`.
2. Beginner chapters 1–8 — a window, a scheme, parcels, uniforms, textures,
   instancing, depth, resize.
3. Intermediate 9–15 — compute+graphics, ping-pong, compute-to-surface,
   withdraw, pacing, the ledger, the warehouse.
4. Compute 16–19 — headless kernels, copies, CPU dispatches, Rust kernels.
5. Fondaco interludes — the machine, the figure language, render-pass policy,
   a real Ekrano frame, shipped vs designed.

Every graphics chapter runs with:

```bash
cd code
cargo run -p tutorial03-parcels
```

Headless stills (used by the figures in `src/img/`):

```bash
GOLDY_EXAMPLE_CAPTURE=../src/img/tutorial03-parcels.png cargo run -p tutorial03-parcels
```

Scheme figures live in `src/figures/` and are explained in
[Figure conventions](./figure-conventions.md). They started as sketches in
`tmp/scheme-figures`; a few labels still lag the `>> take` present grammar.
Trust the chapter crates over an older glyph if they disagree.
