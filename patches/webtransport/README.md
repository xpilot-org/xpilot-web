# Native WebTransport for XPilot servers

> Part of [`xpilot-web`](../../README.md). **Preparation only.** Nothing in this
> directory has been offered to a maintainer, and no pull request has been
> opened against any upstream. Which ports exist and who maintains them:
> [`../PORTS.md`](../PORTS.md).

A browser reaches an XPilot server over [WebTransport / WebSocket](../../protocols/TRANSPORT-PROTOCOL.md)
instead of raw UDP. The game protocol inside is unchanged: each frame is
`[u16be port][classic UDP payload]`. There are three ways to provide that
endpoint; pick the lightest that fits.

```
                         ┌───────────────────────────────────────────────┐
 1. HTTPS meta patch     │ server registers over HTTPS (patches/*.patch) │  no browser transport yet
                         └───────────────────────────────────────────────┘
 2. sidecar              browser ──WT/WSS──► xpilot-edge (own process) ──UDP──► xpilots      no C change
 3. libxpilot_edge       browser ──WT/WSS──► xpilots process [ edge thread ] ──UDP loopback──► game loop
    (this directory)                          └─ same process, same ports, one thing to deploy
```

| Server | Guide | What changes in the server |
| --- | --- | --- |
| C / C++: Classic 4.5.5, NG 4.7.3, TNG 5.1.0, the NG C++ variant | [`c-servers.md`](c-servers.md) | Link `libxpilot_edge`; about 15 lines in `server.c` and the heartbeat hook, using [`common/xpilot_edge_embed.c`](common/xpilot_edge_embed.c) |
| Infinity (WebSocket already native) | [`non-c-forks.md`](non-c-forks.md#infinity) | `-webOrigin` and `-metaWebsocketUrl` (already in the HTTPS meta patch); optional edge for WebTransport |
| JS/TS, Java, Rust, Go, C#, Elixir, … | [`non-c-forks.md`](non-c-forks.md) | Implement the framing natively, or run the sidecar |

## What is in the repo today

| Piece | Where | Verified by |
| --- | --- | --- |
| C ABI header | [`sidecar/include/xpilot_edge.h`](../../sidecar/include/xpilot_edge.h) | `cargo test --all-features` (checks the header declares every export) |
| Rust implementation (feature `ffi`) | [`sidecar/src/ffi.rs`](../../sidecar/src/ffi.rs) | unit tests: config errors, start/query/stop, framing helpers |
| Static + shared build | [`sidecar/scripts/build-libxpilot-edge.sh`](../../sidecar/scripts/build-libxpilot-edge.sh) → `sidecar/dist/` | CI and `test-c-embed.sh` |
| End-to-end C smoke test | [`sidecar/examples/c/embed_demo.c`](../../sidecar/examples/c/embed_demo.c), [`sidecar/scripts/test-c-embed.sh`](../../sidecar/scripts/test-c-embed.sh) | Starts the edge from C, hits `https://127.0.0.1:PORT/healthz`, stops cleanly |
| Server glue (start, transports for heartbeats, stop) | [`common/xpilot_edge_embed.{h,c}`](common) | [`common/run-tests.sh`](common/run-tests.sh) against the real library |
| Per-family server patches | not written yet | see "What is not done" |

## What is not done

* **No server tree has been patched** to call `libxpilot_edge`. The hook points
  in [`c-servers.md`](c-servers.md) were read out of the pinned upstream trees
  (the same ones [`verify-patches.sh`](../tools/verify-patches.sh) builds) but
  the native-edge patches themselves are not written, so they are not
  build-verified. They will be, before any is offered.
* **The embedded edge still talks to the game over loopback UDP** (it is the
  sidecar running in-process). That keeps the game loop untouched and the wire
  protocol identical; a zero-copy in-process path (a callback instead of UDP)
  is a possible later ABI addition, not something to promise a maintainer now.
* **ABI is not frozen.** `xpe_version()` returns the crate version; treat it as
  pre-1.0.
* **Glibc/Linux only so far** (the sidecar's Docker image is Debian). macOS and
  Windows builds of the library are untested.
* **TLS for WSS** can use a CA certificate (`TLS_CERT_PEM` / `TLS_KEY_PEM`);
  WebTransport itself always uses the 13-day self-signed ECDSA certificate and
  `serverCertificateHashes`. Hosts must therefore re-read the certificate hash
  on every heartbeat (the glue does this).

## Operating notes

* **Ports:** one TCP port and the same UDP port (default `4433`) for
  HTTPS/WSS/WebTransport. They must be reachable by the browser and
  **DNS-only** (not behind Cloudflare's proxy).
* **`GAME_ADDR` must be the address the game's UDP sockets listen on.** If the
  server binds `0.0.0.0`, use `127.0.0.1`; if it binds a NIC address, use that
  address (packets to `127.0.0.1` never arrive otherwise).
* **`GAME_PORTS`** is the contact port plus the per-player UDP range
  (`clientPortStart`–`clientPortEnd`). TNG uses a single port.
* **Off by default.** The glue starts nothing unless `XPILOT_EDGE=1`; a failed
  start is logged and the game continues without browser transports.
