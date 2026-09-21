# Resize and re-record

**Crate:** `tutorial08-resize`

Goal: know **when** a retained scheme must be recorded again.

| Event | Re-record? |
|-------|------------|
| New `dt` / uniform bytes via deposit | No |
| `SurfaceExchange::resize` / new `lease_render_target` | Yes |
| Buffer `resize_to` (reslot — new descriptor, same handle) | Yes, retained CBs that baked the old slot |
| Swap which parcel is bound | Yes |
| Return a transient that a retained scheme still names | Yes (invalidates) |

```rust
{{#include ../../code/tutorial08-resize/src/main.rs:rerecord}}
```

Resize rebuilds the pipeline if the format changed, leases a new target, and
binds the exchange again. Submitting the old scheme after a resize would
present into a dead drawable.

Chapter 4 already showed the complementary fact: **data** through a deposit
does not dirty topology.

## Run

```bash
cargo run -p tutorial08-resize
```

Drag the window. The log line `re-recorded scheme` should fire.

<img src="../img/tutorial08.png" alt="Chapter 8 headless capture" />

## Challenge

Count submits vs rerecords over a 5-second resize-free run. They should
diverge: many submits, one record.

## Next

[Compute meets graphics](../intermediate/particles.md)
