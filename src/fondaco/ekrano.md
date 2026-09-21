# A real frame — Ekrano

<img src="../figures/09-ekrano-frame.svg" alt="Ekrano frame scheme" />

This is why the toy graphs exist. Ekrano (Linebender's GPU renderer on
Goldy) records a frame as many compute dispatches: pathtag reduce/scan,
flatten, draw reduce, binning, coarse, path tiling, fine. Fine egresses
the output texture `K`.

Dashed lassos mark the coarse and fine **passes** as documentation, not as
Goldy nodes — each named pill is already a dispatch.

Why `binning → coarse` and not `bbox_clear → pathtag_reduce`: they do not
share a private parcel. `bbox_clear` writes `E`; `pathtag_reduce` writes
`C`. Unordered is allowed. `flatten` joins `D` and `E`.

VRAM under the graph (and the seven-band figure
[13](../figures/13-ekrano-vram-grow.svg)) is the warehouse lesson: retained
config/scene/output stay put; scratch letters appear and vanish on stills;
the frame blur is what Ekrano actually allocates; a size mismatch parks
old spans.

Treat this SVG as a teaching DAG. The live recorder may add or rename
buffers; the claims-derive-edges rule does not change.

## Next

[Shipped vs Designed](./shipped.md)
