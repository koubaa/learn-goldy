# Uniforms via the deposit exchange

**Crate:** `tutorial04-uniforms`

Goal: an animated gradient without rewriting the retained scheme every frame.

<img src="../figures/10-upload.svg" alt="Memory deposit ingress" />

<img src="../figures/20-exchange-seq-deposit.svg" alt="Record once, deposit, submit twice" />

A **deposit** is ingress: host bytes enter the machine through an exchange,
not by mapping the destination parcel. Staging is exchange-owned and never
appears as a warehouse letter.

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

`bind_deposit` records copy topology on `upload_scheme`. It is not a graph
edge in the merchant-visible sense; the figure's ingress triangle *is* the
relationship.

## Each frame: write, submit upload, submit draw

```rust
{{#include ../../code/tutorial04-uniforms/src/main.rs:write}}
```

`write` prepares an occurrence. `upload_scheme.submit()` claims it internally
and the copy dispatch consumes it. Then the retained gradient scheme
resubmits with **zero re-record**. Changing `time` is a data change, not a
binding change.

## Run

```bash
cargo run -p tutorial04-uniforms
```

<img src="../img/tutorial04.png" alt="Chapter 4 headless capture" />

## Challenge

Move the `write` + upload submit *after* the draw submit and explain what you
see (or don't) using RAW on parcel `A`.

## Next

[Textures and samplers](./textures.md)
