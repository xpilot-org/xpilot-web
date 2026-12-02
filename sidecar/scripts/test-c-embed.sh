#!/bin/sh
# Smoke test: build libxpilot_edge, compile the C demo against it, run it, and
# check the embedded edge answers /healthz over TLS while it is up.
set -eu
cd "$(dirname "$0")/.."
scripts/build-libxpilot-edge.sh
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
cc -Wall -Wextra -Werror -I dist/include examples/c/embed_demo.c \
    dist/libxpilot_edge.a -lpthread -ldl -lm -o "$out/embed_demo"
PORT=0 "$out/embed_demo" 3 > "$out/log" &
pid=$!
i=0
while [ ! -s "$out/log" ] && [ $i -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
port=$(sed -n 's/.* port=\([0-9]*\) .*/\1/p' "$out/log")
[ -n "$port" ] || { echo "demo did not start"; cat "$out/log"; exit 1; }
body=$(curl -sk --max-time 5 "https://127.0.0.1:$port/healthz")
[ "$body" = "ok 0" ] || { echo "unexpected /healthz: $body"; exit 1; }
wait "$pid"
grep -q "stopped cleanly" "$out/log"
cat "$out/log"
echo "C embed smoke test: OK"
