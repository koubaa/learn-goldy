# Pipelined frames

**Crate:** `tutorial13-pipeline`

Goal: bound how far the CPU runs ahead of the GPU.

`FrameOrchestrator` is **client pacing**. It does not own VRAM and does not
recycle transients. It holds a ring of submissions.

```rust
{{#include ../../code/tutorial13-pipeline/src/main.rs:orch}}
```

```rust
{{#include ../../code/tutorial13-pipeline/src/main.rs:frame}}
```

- Standalone / readback: `end_frame_standalone` stamps the ring from the
  submission.
- Present: `end_frame_for_present` leaves the slot empty until
  `note_presented`. Without `note_presented`, the orchestrator cannot tell
  the compositor has taken the image, and depth-cap waits go wrong.

Mid-frame, two `scheme.submit()` calls on one context execute in order on
the queue. That is intra-frame overlap of CPU record vs GPU execute, not a
second timeline the application manages.

## Run

```bash
cargo run -p tutorial13-pipeline
```

A purple clear, paced to depth 3.

<img src="../img/tutorial13.png" alt="Chapter 13 headless capture" />

## Challenge

Set max depth to 1 and compare CPU time. Then read
`orch.pending_frames()` each loop.

## Next

[Many schemes, one ledger](./ledger.md)
