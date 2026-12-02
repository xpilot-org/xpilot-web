#!/bin/sh
# Build libxpilot_edge (static + shared) with the `ffi` feature, without
# touching Cargo.toml's default crate types, and stage it in sidecar/dist/:
#   dist/libxpilot_edge.a  dist/libxpilot_edge.so  dist/include/xpilot_edge.h
set -eu
cd "$(dirname "$0")/.."
cargo rustc --lib --release --locked --features ffi \
    --crate-type staticlib --crate-type cdylib
mkdir -p dist/include
cp target/release/libxpilot_edge.a target/release/libxpilot_edge.so dist/
cp include/xpilot_edge.h dist/include/
echo "libxpilot_edge staged in $(pwd)/dist"
