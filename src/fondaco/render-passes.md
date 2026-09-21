# Draws are dispatches, passes are policy

In the machine, a draw may be a dispatch: claims, a gate on either side,
parcel retirement.

In Goldy 0.2/0.3, `render_pass(…).finish()` is **one** fused dispatch. Vulkan
dynamic rendering, a Metal render encoder, and a DX12 render-pass span
only expose a waitable epoch at **check-in of the attachments**.

That fusion is spec §8 (the runtime may fuse if parcel states are
preserved), applied at record time because the portable ABI cannot address
a finer gate. Sticky state inside the pass (bound pipeline, VB) is private
**by API contract**, not because Fondaco forbids per-draw nodes.

Physics that *is* real: while the epoch is open, the color/depth image is
not a stable VRAM identity (tile memory / ROP cache). A compute node that
samples it mid-pass forces a store/load — the cost of splitting.

Consequences you already hit in [depth](../beginner/depth.md):

- Two draws that must depth-test each other share an epoch.
- Compute that consumes the color target is a **later** node.
- Overwriting a vertex parcel used by draw 1 while draw 2 still runs is
  not expressible without splitting the pass.

The dashed seam on the deck in the legend "winks" at finer grain. It is
not a Goldy gate today.
