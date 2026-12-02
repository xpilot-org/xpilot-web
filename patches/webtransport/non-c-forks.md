# WebTransport / WebSocket for non-C ports

C and C++ servers can embed [`libxpilot_edge`](c-servers.md). Servers in other
languages have two options: run the [sidecar](../../sidecar) next to them (no
code change), or implement the transport natively. This guide covers the
native option. **Preparation only**: nothing here has been sent to any
maintainer.

## What a native implementation has to do

The full contract is [`protocols/TRANSPORT-PROTOCOL.md`](../../protocols/TRANSPORT-PROTOCOL.md).
The short version, for a server that already speaks the XPilot UDP protocol:

1. **Accept** `wss://HOST:PORT/udp?port=P` (WebSocket) and/or
   `https://HOST:PORT/udp?port=P` (WebTransport). Reject `Origin`s that are
   not on an allowlist (default `https://play.xpilot.org`; no `Origin` is fine
   for non-browser clients).
2. **Frame** every message as `[u16 big-endian port][payload]`: client → server
   `port` is the destination UDP port, server → client it is the source port.
   Drop frames shorter than 3 bytes, with port `0`, or larger than
   `2 + MAX_DGRAM` (2048 by default).
3. **Hand the payload to the game** as if it had arrived on UDP port `port`
   (an in-process server can skip the socket entirely); send replies back with
   the source port. Only ports the game actually uses are valid.
4. **Answer `hello` / `ping` / `rebind`** JSON control messages
   (text frames on WebSocket; a datagram starting with `{` on WebTransport).
5. **WebTransport only:** datagrams are limited to roughly 1150–1200 bytes;
   send larger frames on a unidirectional stream (one packet per stream, same
   bytes). Serve an ECDSA P-256 certificate valid at most 14 days and publish
   `SHA-256(leaf DER)` in Base64 as `transports.certHashSha256`.
6. **Rate-limit per session** (the sidecar's defaults: 120 packets/s,
   64 KiB/s, 8 sessions per IP) and idle out after 120 s.
7. **Advertise** the endpoints in the HTTPS meta heartbeat's `transports`
   object ([`HTTPS-API.md`](../../protocols/HTTPS-API.md)).

A minimal framing reference in TypeScript:

```ts
export function split(buf: Uint8Array, maxPayload = 2048): [port: number, payload: Uint8Array] | null {
  if (buf.length < 3 || buf.length > maxPayload + 2) return null;
  const port = (buf[0] << 8) | buf[1];
  return port === 0 ? null : [port, buf.subarray(2)];
}

export function prepend(port: number, payload: Uint8Array): Uint8Array {
  const out = new Uint8Array(2 + payload.length);
  out[0] = port >> 8; out[1] = port & 0xff;
  out.set(payload, 2);
  return out;
}
```

The reference test vectors are the unit tests in
[`sidecar/src/frame.rs`](../../sidecar/src/frame.rs) and
[`sidecar/tests/integration.rs`](../../sidecar/tests/integration.rs).

WebSocket is available in every runtime and is the portable choice.
WebTransport server support varies by language and runtime and changes quickly;
check the current state in your stack before committing to it. Because
WebTransport needs a self-signed certificate hash rather than a CA, the
sidecar remains the simplest way to add it to any server.

## Infinity

[`kekyo/xpilot-infinity`](https://github.com/kekyo/xpilot-infinity) already
serves WebSocket (`xpilot-infinity-v1`, `/xpilot`, default port `15347`)
natively, and `XPilot JS` plays on it. What is missing is registration and a
few operator knobs, which the existing
[`infinity-https-meta-and-multiorigin.patch`](../infinity-https-meta-and-multiorigin.patch)
covers (build-verified):

* HTTPS heartbeats to `meta` and `meta2`, one record per listener;
* `-webOrigin` as a comma-separated list, so `https://play.xpilot.org` can sit
  next to the server's own origin;
* `-metaWebsocketUrl wss://host/xpilot` advertised as `transports.websocket`.

```sh
xpilot-infinity-server -listen udp:15345,websocket:15347 \
  -webOrigin "https://game.example,https://play.xpilot.org" \
  -metaWebsocketUrl wss://game.example/xpilot -reportMeta
```

For **WebTransport** on Infinity: run `xpilot-edge` next to the server
(Infinity's UDP listener on `15345` is an ordinary XPilot UDP contact port), or
link `libxpilot_edge` into the *native* C build with the same glue as the other
C servers. The Node/WASM host cannot link a native library; use the sidecar
there. Nothing is required for browsers that already join over `wss://`.

## Independent projects (own protocols)

jxpilot (Java), xpilot.io (Rust/WASM, WebRTC), ypilot, ex_pilot and the .NET
remake do not speak the XPilot UDP protocol with XPilot JS, so a transport
patch would not make them playable from `play.xpilot.org`. The
useful, optional step for them is an HTTPS heartbeat: it is one `POST
/v1/heartbeat` with JSON and needs no library (see the
[API](../../protocols/HTTPS-API.md)). For **xpilot-arcade** (TypeScript,
planning) the framing above and the heartbeat can be adopted from day one.

## Checklist before offering anything to a maintainer

- [ ] The offer is a listing and a pointer to the specs unless they ask for code
- [ ] For Infinity: the existing patch builds against their current `main`, not just the pinned `8f6b23c`
- [ ] For a new native implementation: it passes the framing vectors and joins from XPilot JS against a live instance
