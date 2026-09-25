# Figure conventions

You have already seen one real scheme: chapter 1's `add` dispatch. This page
is the glyph key those drawings use. It is not a program.

<img src="figures/00-legend.svg" alt="Scheme glyph key" />

Read it top to bottom:

| Glyph | Meaning |
|-------|---------|
| Pill | A **dispatch** (compute, copy, or a fused render pass) |
| Square | Buffer parcel |
| Triangle | Texture parcel |
| Letter | Identity. Same letter = same parcel; **color is the claim** |
| Green | Public / read |
| Red | Private / read-write |
| Yellow dashed | Private-inaugural (`Overwrite`, `Clear`, `Discard`) — exclusive write that does not depend on prior contents |
| Bordered deck | One render-pass node. Arrows hit the hull. Glyphs on a layer are that draw. The attachment sits on the rail |
| Triangle on the scheme box | **Exchange**. Pointing in = ingress (deposit); pointing out = egress (present, host take) |
| White circle outside | Foreign artifact derived from a letter. It is not a parcel and occupies no VRAM cell |
| Gray warehouse band | One heap. Letter = owner. Coarse hatch = free. Fine hatch = allocated but unused. Tilted region = transient; the crease is its frontier |
| Dotted ring, lowercase letter | Scheme-local **temporary** (`Scheme::temporary_buffer`). The ring does not change the claim color. The host never takes it |

Scheduling arrows address the **dispatch hull**, never a parcel glyph. The
left-hand column of each graph figure is the **recording**; the right-hand
graph is **derived**. There is no `add_edge` API.

Kernel fusion figures draw two derived graphs, one above the other. The top
one is the **recorded graph**, which the scheme never rewrites. The bottom one
is the **execution plan** the scheme actually submits. A fused pill's label
joins its constituents' labels with `+`, and it carries one claim per
distinct parcel.

Each chapter figure is that chapter's crate. `23-exchange-seq-encoder.svg`
is **Designed**, not shipped. `09-ekrano-frame.svg` is the Ekrano interlude's
frame, not a tutorial crate.

If a figure and a chapter crate disagree, the crate is right.
