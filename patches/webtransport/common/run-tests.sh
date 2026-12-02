#!/bin/sh
# Build libxpilot_edge and run the embed-helper test against it.
# Needs a Rust toolchain (see sidecar/rust-toolchain.toml) and a C compiler.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
sidecar="$here/../../../sidecar"
"$sidecar/scripts/build-libxpilot-edge.sh"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
${CC:-cc} -std=c99 -D_POSIX_C_SOURCE=200809L -Wall -Wextra -Werror -O1 -g \
    -I "$sidecar/dist/include" -I "$here" \
    "$here/xpilot_edge_embed.c" "$here/test_embed.c" \
    "$sidecar/dist/libxpilot_edge.a" -lpthread -ldl -lm -o "$out/t"
"$out/t"
echo "webtransport/common run-tests: OK"
