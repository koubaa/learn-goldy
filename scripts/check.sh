#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "== mdbook build =="
mdbook build

echo "== cargo fmt =="
# Format only this workspace. `cargo fmt --all` can follow the path dep into ../goldy.
find code -name '*.rs' ! -path '*/target/*' -print0 | xargs -0 rustfmt --edition 2021 --config max_width=120 --check

echo "== cargo check =="
cargo check --manifest-path code/Cargo.toml --workspace

echo "== cargo clippy =="
cargo clippy --manifest-path code/Cargo.toml --workspace -- -D warnings

if [[ "${LEARN_GOLDY_CAPTURE:-}" == "1" ]]; then
  echo "== headless captures =="
  mkdir -p src/img
  export GOLDY_EXAMPLE_CAPTURE_FRAMES="${GOLDY_EXAMPLE_CAPTURE_FRAMES:-1}"
  export GOLDY_EXAMPLE_CAPTURE_WIDTH="${GOLDY_EXAMPLE_CAPTURE_WIDTH:-640}"
  export GOLDY_EXAMPLE_CAPTURE_HEIGHT="${GOLDY_EXAMPLE_CAPTURE_HEIGHT:-480}"
  crates=(
    tutorial02-scheme
    tutorial03-parcels
    tutorial04-uniforms
    tutorial05-textures
    tutorial06-instancing
    tutorial07-depth
    tutorial08-resize
    tutorial09-particles
    tutorial10-life
    tutorial11-compute-to-surface
    tutorial13-pipeline
    tutorial15-warehouse
  )
  for crate in "${crates[@]}"; do
    slug="${crate#tutorial}"
    slug="${slug%%-*}"
    out="$ROOT/src/img/tutorial${slug}.png"
    echo "capturing $crate -> $out"
    GOLDY_EXAMPLE_CAPTURE="$out" cargo run --manifest-path code/Cargo.toml -p "$crate"
  done

  echo "== headless compute chapters =="
  for crate in tutorial01-add tutorial12-readback tutorial14-ledger tutorial16-compute tutorial17-ops tutorial18-cpu \
    tutorial19-tensors tutorial20-fused-kernel tutorial21-auto-fusion tutorial22-temporaries tutorial23-semantic-fusion; do
    echo "running $crate"
    GOLDY_EXAMPLE_CAPTURE=1 cargo run --manifest-path code/Cargo.toml -p "$crate"
  done
fi

echo "ok"
