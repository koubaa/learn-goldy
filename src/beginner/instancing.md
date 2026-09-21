# Instancing

**Crate:** `tutorial06-instancing`

Goal: one draw, many quads. Instance data lives in a `Scattered` parcel the
vertex shader indexes with `InstanceId`.

```rust
{{#include ../../code/tutorial06-instancing/src/main.rs:instances}}
```

```rust
{{#include ../../code/tutorial06-instancing/src/main.rs:record}}
```

`draw(0..6, 0..NUM)` is six vertices (two triangles) times `NUM` instances.
The pass claims the instance buffer **Read**. There is no compute in this
chapter; chapter 9 will update a similar buffer every frame.

## Run

```bash
cargo run -p tutorial06-instancing
```

<img src="../img/tutorial06.png" alt="Chapter 6 headless capture" />

## Challenge

Drive `rotation` from a deposit each frame without re-recording. You already
know the pattern from [uniforms](./uniforms.md).

## Next

[The depth buffer and the render cluster](./depth.md)
