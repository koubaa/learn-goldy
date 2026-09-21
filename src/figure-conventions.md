# Figure conventions

The SVGs in `figures/` use one notation for every scheme in this book. The
authoritative glyph key is the figure itself:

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
| Triangle on the scheme box | **Exchange**. Pointing in = ingress (deposit); pointing out = egress (present, withdraw) |
| White circle outside | Foreign artifact derived from a letter. It is not a parcel and occupies no VRAM cell |
| Gray warehouse band | One heap. Letter = owner. Coarse hatch = free. Fine hatch = allocated but unused. Tilted region = transient; the crease is its frontier |

Scheduling arrows address the **dispatch hull**, never a parcel glyph. The
left-hand column of each graph figure is the **recording**; the right-hand
graph is **derived**. There is no `add_edge` API.

## Status of these drawings

They began as working sketches. Known follow-ups against the current Goldy
branch:

- Surface settlement in code is `(&mut submission >> &present).take()?`. Host
  readback is the same operator on a parcel (`>> &*buf`). Deposit still uses
  `DepositTransaction::write`. Sequence figures 20–22 keep the machine's
  claim/consume story; the chapters spell the live API.
- Figure `23-exchange-seq-encoder.svg` is **Designed**, not shipped.
- `09-ekrano-frame.svg` is a teaching DAG for Ekrano's frame, not a bit-exact
  dump of today's recorder.

If a figure and a chapter crate disagree, the crate is right.
