#!/usr/bin/env bash
# Bouwt PewPatrol: tests, webapp (egui → wasm32 + wasm-bindgen) naar crates/pewpatrol-ui/dist, en de server
# als statische binary (musl, met de webapp erin) voor x86_64 en aarch64 (Flipper One, Raspberry Pi, ...).
#   nix shell nixpkgs#wasm-bindgen-cli_0_2_129 -c scripts/build.sh            # alles
#   scripts/build.sh --snel                                                   # alleen x86_64
set -euo pipefail
cd "$(dirname "$0")/.."

cargo test -q -p pewpatrol
cargo build --release -p pewpatrol-ui --target wasm32-unknown-unknown
rm -rf crates/pewpatrol-ui/dist && mkdir -p crates/pewpatrol-ui/dist
wasm-bindgen --target web --no-typescript --out-dir crates/pewpatrol-ui/dist target/wasm32-unknown-unknown/release/pewpatrol-ui.wasm
cp crates/pewpatrol-ui/web/index.html crates/pewpatrol-ui/dist/

mkdir -p dist
targets=(x86_64-unknown-linux-musl)
[ "${1:-}" = "--snel" ] || targets+=(aarch64-unknown-linux-musl)
for t in "${targets[@]}"; do
  rustup target add "$t" >/dev/null 2>&1 || true
  cargo zigbuild --release -p pewpatrol --target "$t"
  cp "target/$t/release/pewpatrol" "dist/pewpatrol-${t%%-*}"
done
ls -la crates/pewpatrol-ui/dist dist
