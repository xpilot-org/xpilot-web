# xpilot-web

**Bringing XPilot to the web era.**

XPilot was built in 1991, before the web even existed. The game clients
and servers:

- make rich use of protocols and ports, which means cumbersome network
  and router configuration, and restricted hosting options
- were primarily built for Unix workstations and servers, which are not
  the common computing environments today
- predate modern transport encryption, leaving discovery and connections
  unencrypted

`xpilot-web` is an effort to modernize XPilot for the web era, making it
easy to host and play while being more secure and interoperable — without
breaking Classic, NG, TNG, or Infinity. The full story, with diagrams, is
at [www.xpilot.org/modern/](https://www.xpilot.org/modern/).

## Two parts

**1. Web protocols** — align protocols with modern standards: HTTPS
discovery and browser-ready transports; the game wire protocols stay as
they are.

- **[Protocol specs](protocols/)** — the [HTTPS meta API](protocols/HTTPS-API.md) and the [WebTransport / WebSocket game transport](protocols/TRANSPORT-PROTOCOL.md)
- **[xpilot-edge](sidecar/)** — a drop-in sidecar that gives an unchanged server browser transports, also buildable as an embeddable C library, `libxpilot_edge`
- **[Server patches](patches/)** — HTTPS meta registration for Classic, NG, TNG, and Infinity, plus the [port inventory](patches/PORTS.md) and [native WebTransport guides](patches/webtransport/README.md)
- **[xpilot-meta](https://github.com/xpilot-org/xpilot-meta)** — the HTTPS server directory, plus the classic-protocol meta and the bridge between them

**2. Web apps** — leverage modern browsers for fast, easy play: find a
game and join it from a browser tab on [play.xpilot.org](https://play.xpilot.org).

- **[xpilot-play](https://github.com/xpilot-org/xpilot-play)** — the web portal: lobby, Direct Connect, and home for pilot accounts, ship editor, and map editor
- **[xpilot-js](https://github.com/xpilot-org/xpilot-js)** — XPilot JS, the native browser game client (Classic, NG/TNG, Infinity)

The specs, sidecar, and patches live in this repo, along with the roadmap
below. Related: [xpilot-classic](https://github.com/xpilot-org/xpilot-classic)
(Classic source and releases) and [xpilot.org](https://github.com/xpilot-org/xpilot.org)
(the website). The classic UDP/TCP meta protocol is documented in
[`xpilot-meta/docs/PROTOCOL.md`](https://github.com/xpilot-org/xpilot-meta/blob/main/docs/PROTOCOL.md).

## How the pieces fit

```
                         HTTPS  GET /v1/servers.json
 browser ─ play.xpilot.org ──────────────────────────────►  HTTPS meta (xpilot-meta)
   │       (xpilot-play lobby)                                    ▲
   │                                                              │ POST /v1/heartbeat
   └─ XPilot JS (xpilot-js) ──WebTransport / WSS──► xpilot-edge ──┤ (patched server or sidecar)
                                                    (sidecar/)    │
                                                        │ UDP     │
                                                        ▼         │
                                         xpilots (Classic / NG / TNG / Infinity)
```

A server without a sidecar is still reachable from the browser through
the UDP relay, as long as it is on the public meta list.

## For server maintainers and operators

- **No code changes:** run the [sidecar](sidecar/README.md) next to
  `xpilots` for direct WebTransport / WebSocket play from the browser.
- **HTTPS meta (before the end of 2027):** apply the [reference patch](patches/README.md)
  for your server family, or lift `patches/common/meta_https.c` into your tree.
- **One process instead of two (C/C++ servers):** link
  [`libxpilot_edge`](sidecar/README.md#libxpilot_edge-embeddable-c-library) and
  start the edge inside the server ([guide](patches/webtransport/c-servers.md)).
  Preparation only for now.
- **Already have WebSocket (Infinity):** allow `https://play.xpilot.org`
  in `-webOrigin` and advertise your `wss://` endpoint in heartbeats
  (see the Infinity patch).

## Roadmap and tracking

The roadmap for every xpilot-org repo lives in [ROADMAP.md](ROADMAP.md): five
tracks (Play, Connect, Directory, Servers and ops, Community), each split into
Now, Next and Later, with links to the GitHub issues that carry the work.

## License

GPL-2.0-only; see [LICENSE](LICENSE). Patches follow the license of the
server they apply to. Report security issues through
[private vulnerability reporting](https://github.com/xpilot-org/xpilot-web/security/advisories/new).
