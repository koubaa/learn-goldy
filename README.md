# Learn Goldy

A hands-on tutorial for [Goldy](https://github.com/koubaa/goldy), in the spirit of
[Learn Wgpu](https://sotrh.github.io/learn-wgpu/). Each chapter is a runnable crate
that path-depends on a sibling `goldy` checkout.

## Read the book

```bash
mdbook serve --open
```

Requires [mdBook](https://rust-lang.github.io/mdBook/).

## Run a chapter

From `code/`:

```bash
cargo run -p tutorial01-add
cargo run -p tutorial03-parcels
```

Headless capture (one still PNG):

```bash
GOLDY_EXAMPLE_CAPTURE=../src/img/tutorial03.png \
GOLDY_EXAMPLE_CAPTURE_FRAMES=1 \
cargo run -p tutorial03-parcels
```

## Layout

| Path | Role |
|------|------|
| `src/` | mdBook pages |
| `src/figures/` | Scheme figures (Fondaco notation) |
| `code/` | Cargo workspace; one binary crate per chapter |
| `code/common/` | Shared window, capture, and fusion-report helpers |
| `code/shaders/` | Slang sources included by the chapters |

`goldy` is expected at `../goldy` (this workspace lives next to it under `kob3/`),
on the `benchmark` branch for the tensor and kernel fusion chapters.

## Check

```bash
./scripts/check.sh
```

`mdbook build`, `cargo clippy --workspace -- -D warnings`, and optional GPU
captures:

```bash
LEARN_GOLDY_CAPTURE=1 ./scripts/check.sh
```

Captures land in `src/img/tutorialNN.png` and are committed.
