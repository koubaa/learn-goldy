<p align="center">
  <img src="assets/goldy.png" alt="Goldy" width="240">
</p>

# Learn Goldy

This book teaches [Goldy](https://github.com/koubaa/goldy) the way
[Learn Wgpu](https://sotrh.github.io/learn-wgpu/) teaches wgpu: one small crate
per chapter, each one runnable, each one adding one idea.

You start with a complete program — a Rust compute kernel that adds two
buffers and prints the result. Only after that shape is in your hands does
the book name **scheme**, **parcel**, and **claim**, and only then does it
draw the recording you already ran.

Goldy is a GPU runtime for the **Fondaco Machine**. You do not write descriptor
sets, image-layout transitions, or swapchain semaphores. You record a scheme
— dispatches plus claims on parcels — and the runtime derives the graph.

| If you know this | Goldy says |
|------------------|------------|
| Command buffer / render graph | Scheme |
| Buffer / texture | Parcel (stable identity; backing may move) |
| Descriptor binding | Kernel argument / `with_parcel` + a typed Slang parameter |
| Barrier | Derived from claims; you do not author it |
| Swapchain present / readback | Exchange, settled with `>> take` |
| Fence wait | Settlement (`Submission`) |

The chapters path-depend on a sibling `goldy` checkout. The tensor and kernel
fusion chapters need the `benchmark` branch, and every chapter builds against
it. APIs here match that branch — `Runtime` instead of
`Device`, present and host read as `(&mut submission >> …).take()?`.

## How to use the book

1. [Installation](./installation.md) — toolchain and `GOLDY_BACKEND`.
2. Chapter 1 — a working Rust kernel, no diagram yet.
3. Chapter 2 — name the scheme, then put one on a window.
4. Beginner graphics — triangle, uniforms, textures, instancing, depth, resize.
5. Intermediate — compute+graphics, ping-pong, pacing, the ledger, the warehouse.
6. Compute — the same kernel in Slang, copies, CPU dispatches.
7. Tensors and kernel fusion — tensor views, composed dispatches, automatic
   fusion, scheme-local temporaries, and fusion of tensor operations.
8. Fondaco interludes — the machine, the figure language, an Ekrano frame.

Every chapter crate runs with:

```bash
cd code
cargo run -p tutorial01-add
```

Headless stills for windowed chapters:

```bash
GOLDY_EXAMPLE_CAPTURE=../src/img/tutorial03.png cargo run -p tutorial03-parcels
```

Each scheme figure is drawn for **that chapter's recording**. If a figure and
a crate disagree, the crate is right.
