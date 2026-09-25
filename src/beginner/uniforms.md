# Uniforms via the deposit exchange

**Crate:** `tutorial04-uniforms`

Goal: an animated gradient without rewriting the retained scheme every frame.

<img src="../figures/gradient.svg" alt="Deposit A, gradient pass reads A, present C" />

A **deposit** is ingress: host bytes enter the machine through an exchange,
not by mapping the destination parcel. Staging is exchange-owned and never
appears as a warehouse letter. This figure is the `gradient` pass in this
crate: uniform parcel `A`, inaugural target `C`.

## Broadcast parcel

The time uniform is `BufferKind::Broadcast` — wave-broadcast constants, not
scattered storage. The scheme node **reads** it:

```rust
{{#include ../../code/tutorial04-uniforms/src/main.rs:record}}
```

## Bind deposit once

```rust
{{#include ../../code/tutorial04-uniforms/src/main.rs:deposit}}
```

`bind_deposit` records copy topology on `upload_scheme`. The ingress triangle
*is* that relationship.

## Each frame: tender, submit upload, submit draw

```rust
{{#include ../../code/tutorial04-uniforms/src/main.rs:write}}
```

`<<` tenders an occurrence for this submission. `upload_scheme.submit()` copies into `A`.
Then the retained gradient scheme resubmits with **zero re-record**.
Changing `time` is a data change, not a binding change.

## Run

```bash
cargo run -p tutorial04-uniforms
```

<img src="../img/tutorial04.png" alt="Chapter 4 headless capture" />

## Challenge

Move the `<<` + upload submit *after* the draw submit and explain what you
see (or don't) using RAW on parcel `A`.

## Next

[Textures and samplers](./textures.md)
