# The depth buffer and the render cluster

**Crate:** `tutorial07-depth`

Goal: two overlapping quads, depth tested. In the Fondaco machine a **draw
can be a dispatch**. Goldy records both draws as **one** scheme node because
2026 APIs only gate at the framebuffer epoch.

<img src="../figures/12-depth-quads.svg" alt="Two draws in one render cluster" />

The bordered deck is one graph node. Arrows hit the hull. Glyphs on a layer
are that draw's claims (`A` warm, `B` cool, both public). `C` on the rail is
the color attachment (inaugural clear). Depth is cleared inside the same
epoch.

```rust
{{#include ../../code/tutorial07-depth/src/main.rs:record}}
```

`lease_render_target(..., Some(DepthFormat::Depth32Float))` checks depth out
with color. `clear_depth(1.0)` is pass-local, not a second scheme node.

You **cannot** overwrite `warm` from a later compute node until the **whole
pass** has retired. Splitting the pass (`Load` the target) is the portable
gate, and it costs a store/load. See
[Draws are dispatches, passes are policy](../fondaco/render-passes.md).

## Run

```bash
cargo run -p tutorial07-depth
```

The nearer quad occludes the farther one.

<img src="../img/tutorial07.png" alt="Chapter 7 headless capture" />

## Challenge

Swap the two `draw` calls. Does occlusion change? (Depth test is `Less`;
draw order still matters for equal depth, not for these z values.)

## Next

[Resize and re-record](./resize.md)
