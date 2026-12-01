# xpilot-web

**Bringing XPilot to the web era.**

XPilot was born in 1991–92, before the web. Its servers find each other
through a UDP/TCP meta server and its clients speak raw UDP to game
servers. That still works, but browsers can't send raw UDP, NATs and
firewalls get in the way, and nothing is encrypted.

`xpilot-web` is the umbrella for the modern pieces: the **protocol
specs**, the **sidecar** that gives any unchanged server a browser
transport, and the **reference patches** that teach existing servers the
HTTPS meta. It is also where we track everything else needed to make
XPilot fully playable on the web. The full story, with diagrams, is at
[www.xpilot.org/modern/](https://www.xpilot.org/modern/).

## The four repos

| Repo | What it is |
| --- | --- |
| **[xpilot-web](https://github.com/xpilot-org/xpilot-web)** (this repo) | Umbrella: protocol specs, the `xpilot-edge` sidecar, reference server patches, and the roadmap |
| [xpilot-play](https://github.com/xpilot-org/xpilot-play) | The [play.xpilot.org](https://play.xpilot.org) web portal: live lobby, one-click Join, Direct Connect, and the future home of pilot accounts, the ship editor, and the map editor |
| [xpilot-js](https://github.com/xpilot-org/xpilot-js) | **XPilot JS**, the native TypeScript + Canvas browser game client (Classic 4.5.5, NG/TNG, Infinity), served at `play.xpilot.org/join` |
| [xpilot-meta](https://github.com/xpilot-org/xpilot-meta) | The HTTPS meta server at `meta2.xpilot.org` (Rust Cloudflare Worker + Durable Object), plus the open-source classic-protocol meta and the bridge that keeps both in sync |

Related: [xpilot-classic](https://github.com/xpilot-org/xpilot-classic)
(Classic 4.5.5 source and releases) and
[xpilot.org](https://github.com/xpilot-org/xpilot.org) (the website).

## What's in this repo

```
protocols/   canonical specs
  HTTPS-API.md            HTTPS meta API v1: /v1/servers.json, /v1/heartbeat,
                          transports, meta/meta2 failover, UDP end-of-life
  TRANSPORT-PROTOCOL.md   WebTransport / WebSocket / TLS game transport:
                          endpoints, cert hashes, framing, client fallback order
sidecar/     xpilot-edge: single-binary Rust sidecar (WebTransport + WSS on :4433)
             that sits next to an unchanged xpilots server
patches/     reference patches adding HTTPS meta registration to Classic 4.5.5,
             NG, TNG, and Infinity, the shared C helper (common/meta_https.{h,c}),
             and tools/verify-patches.sh
```

The classic UDP/TCP meta protocol that unpatched servers still speak is
documented with its implementation in
[`xpilot-meta/docs/PROTOCOL.md`](https://github.com/xpilot-org/xpilot-meta/blob/main/docs/PROTOCOL.md).

## How the pieces fit

```
                         HTTPS  GET /v1/servers.json
 browser ─ play.xpilot.org ──────────────────────────────►  meta2.xpilot.org (xpilot-meta)
   │       (xpilot-play lobby)                                    ▲
   │                                                              │ POST /v1/heartbeat
   └─ XPilot JS (xpilot-js) ──WebTransport / WSS──► xpilot-edge ──┤ (patched server or sidecar)
                                                    (sidecar/)    │
                                                        │ UDP     │
                                                        ▼         │
                                         xpilots (Classic / NG / TNG / Infinity)
```

A server that has no sidecar yet is still reachable from the browser
through the UDP relay at `wisp.xpilot.org`, but only if it is on the
public meta list.

## For server maintainers and operators

- **No code changes:** run the [sidecar](sidecar/README.md) next to
  `xpilots` for direct WebTransport / WebSocket play from the browser.
- **HTTPS meta:** apply the [reference patch](patches/README.md) for your
  server family, or lift `patches/common/meta_https.c` into your tree.
- **Already have WebSocket (Infinity):** allow `https://play.xpilot.org`
  in `-webOrigin` and advertise your `wss://` endpoint in heartbeats
  (see the Infinity patch).

## Roadmap and tracking

The moving pieces, by repo. Open items are what's left to make XPilot on
the web a reality.

**xpilot-web (protocols, sidecar, patches)**
- [x] HTTPS meta API v1 spec, with meta/meta2 failover and the `transports` object
- [x] WebTransport / WebSocket transport spec, with `serverCertificateHashes` and fallback order
- [x] `xpilot-edge` sidecar live on `game1.xpilot.org:4433`
- [x] Reference HTTPS meta patches for Classic 4.5.5, NG, TNG, and Infinity, build-verified
- [ ] Offer the patches and sidecar to the NG, TNG, and Infinity maintainers
- [ ] Prebuilt sidecar images and binaries
- [ ] Native WebTransport / WebSocket inside the C/C++ servers, so no sidecar is needed

**xpilot-play (play.xpilot.org)**
- [x] Live lobby from the HTTPS meta, one-click Join, Direct Connect
- [x] Linux/WASM (unkernel) fallback for the original clients
- [ ] Pilot accounts
- [ ] Ship editor
- [ ] Map editor

**xpilot-js (XPilot JS client)**
- [x] Classic 4.5.5, NG/TNG, and Infinity protocols over WebTransport, WebSocket, and the UDP relay
- [ ] Crisp HiDPI vector rendering for every HUD and item icon
- [ ] Closer parity with the desktop clients (options, key bindings, sounds)

**xpilot-meta (HTTPS meta server)**
- [x] `meta2.xpilot.org` HTTPS directory (Cloudflare Worker + Durable Object)
- [x] Bridge mirroring the classic `meta.xpilot.org` list into the HTTPS API
- [ ] Serve the HTTPS API on `meta.xpilot.org` too
- [ ] Retire raw-UDP meta registration at the end of 2027

## License

GPL-2.0-only; see [LICENSE](LICENSE). Patches follow the license of the
server they apply to. Report security issues through
[private vulnerability reporting](https://github.com/xpilot-org/xpilot-web/security/advisories/new).
