# XPilot roadmap

The one place for what is shipped, what is next and what is parked across the
[xpilot-org](https://github.com/xpilot-org) repos. Work items are GitHub issues
in the repo that owns them, labelled by track (`track:play`, `track:connect`,
`track:directory`, `track:ops`, `track:community`). Design documents
(protocols, audio, architecture) are linked from here; they don't track status.

**Now** is this week, **Next** is the following few weeks, **Later** is
unscheduled. Last updated 2026-12-16.

## Status at a glance

- XPilot JS **0.5.23** is live at [play.xpilot.org/join](https://play.xpilot.org/join).
- game1.xpilot.org runs Classic 4.5.5 and TNG 5.1. Both are listed on [meta2.xpilot.org](https://meta2.xpilot.org/v1/servers.json) with WebTransport.
- 2026-12-15 fixes: game1 WebTransport restored ([xpilot-web#9](https://github.com/xpilot-org/xpilot-web/issues/9)). The hung game1 servers were restarted, and a watchdog now restarts them if they hang again ([xpilot-infra#1](https://github.com/xpilot-org/xpilot-infra/issues/1)). The droplet was patched and rebooted ([xpilot-infra#2](https://github.com/xpilot-org/xpilot-infra/issues/2)).

## 1. Play: client, audio, portal

Repos: [xpilot-js](https://github.com/xpilot-org/xpilot-js), [xpilot-play](https://github.com/xpilot-org/xpilot-play)

Shipped
- [x] Classic 4.5.5, NG/TNG and Infinity protocols over WebTransport, WebSocket and the UDP relay
- [x] Live lobby from the HTTPS meta, one-click Join, Direct Connect
- [x] Linux/WASM (unkernel) fallback for the original clients
- [x] Controls and key bindings overlay (0.5.12)
- [x] Sound effects, opt-in and off by default, with an Audio pane and a generated thrust loop (0.5.14–0.5.23: thrust loop, explosions, tractor beam, bounces, pickups)
- [x] Gamepad support (0.5.18; not yet tried on a physical controller)
- [x] All 21 classic item icons as crisp vectors (0.5.11); canvas renders at up to 3x device pixels

Now
- [ ] Serve `/join/version.json` from the client ([xpilot-js#35](https://github.com/xpilot-org/xpilot-js/issues/35))
- [ ] Lobby reads the client version instead of a hardcoded label ([xpilot-play#7](https://github.com/xpilot-org/xpilot-play/issues/7))
- [ ] Gamepad test on real hardware; feedback on sound-on Audio pane and thrust
- [ ] Audio phase 2 ([plan](https://cursor.com/canvas/store-98d6421c-1de6-4622-bef4-e5fd0746b3ef/9e5787a0-d5af-48a2-afb6-2eccec25f16f)): server sound events drive the effects, with client cues only for latency-sensitive or unreported sounds. Ships in four releases:
  - [ ] A. Server events on, a pack.json mapping for all 83 classic ids, dedupe, a springy bounce, and an explosion for each object whose tail scales with its size (0.5.24, [xpilot-js#40](https://github.com/xpilot-org/xpilot-js/issues/40))
  - [ ] B. Central mixer (priority, voice caps, ducking), Effects/UI/Engine sliders, spark crackle (0.5.25, [xpilot-js#41](https://github.com/xpilot-org/xpilot-js/issues/41))
  - [ ] C. Stereo panning, full palette, game-state cues (low fuel, respawn, ball, round) (0.5.26, [xpilot-js#42](https://github.com/xpilot-org/xpilot-js/issues/42))
  - [x] D. Loudness normalization with a CI check, soundboard, offline-render tests (0.5.28 on `xpilot-js` main, [xpilot-js#43](https://github.com/xpilot-org/xpilot-js/issues/43))

Next
- [ ] Crisp vector HUD panels and text (item icons are done)
- [ ] HUD extras: kill feed, respawn countdown, team colours, talk history, touch controls
- [ ] Instant practice: fly against robots in the page before joining a game

Later
- [ ] Audio phase 3: music, ambience, more packs, per-map packs
- [ ] BloodsPilot protocol in XPilot JS (the Linux/WASM fallback covers it today)
- [ ] NG 4.7.3 Linux/WASM colours and mouse steering ([xpilot-play#1](https://github.com/xpilot-org/xpilot-play/issues/1))
- [ ] Pilot accounts, then a ship editor, then a map editor
- [ ] Scoreboards and tournaments, one-click server deploy, voice

## 2. Connect: edge, relay, protocols, outreach

Repo: [xpilot-web](https://github.com/xpilot-org/xpilot-web)

Shipped
- [x] HTTPS meta API v1 spec, with meta/meta2 failover and the `transports` object
- [x] WebTransport / WebSocket transport spec, with `serverCertificateHashes` and fallback order
- [x] `xpilot-edge` sidecar running next to public servers (game1)
- [x] Reference HTTPS meta patches for Classic 4.5.5, NG, TNG and Infinity, build-verified
- [x] [Inventory of every active port and its upgrade path](patches/PORTS.md)
- [x] `libxpilot_edge`, an embeddable C-ABI build of the edge, with C smoke tests and server glue
- [x] game1 WebTransport restored after the Dec 13 rotation failure ([#9](https://github.com/xpilot-org/xpilot-web/issues/9))

Now
- [ ] Rotate the WebTransport certificate without rebinding, and exit if WebTransport dies. Must ship before the next rotation on 2026-12-25 ([#10](https://github.com/xpilot-org/xpilot-web/issues/10))

Next
- [ ] One relay: retire the Node WS→UDP gateway in favour of xpilot-edge once it covers the allowlist and per-IP caps
- [ ] Outreach to the Classic-family, NG, TNG and Infinity maintainers. Outreach comes first; no pull requests until a maintainer is in the loop

Later
- [ ] Edge distribution: native-edge patches linking `libxpilot_edge` (Classic, NG, TNG), WebTransport helpers for non-C ports, prebuilt sidecar images and `libxpilot_edge`
- [ ] Parked research: JSON-RPC control plane, 60 Hz binary datagrams, `xpilot-server-rs` (design notes in xpilot-js `ARCHITECTURE.md`)

## 3. Directory: meta servers

Repos: [xpilot-meta](https://github.com/xpilot-org/xpilot-meta), xpilot-meta-classic (private)

Shipped
- [x] HTTPS server directory at `meta2.xpilot.org` (Cloudflare Worker + Durable Object)
- [x] Bridge mirroring the classic `meta.xpilot.org` list into the HTTPS API
- [x] Classic meta hardening: loopback-only admin, segfault fix, pinned build image

Now
- [ ] Serve the HTTPS API on `meta.xpilot.org` too (its TLS handshake fails today) ([xpilot-play#6](https://github.com/xpilot-org/xpilot-play/issues/6))

Next
- [ ] Rust classic-protocol meta (running in shadow): compare it with the C meta for two weeks, then promote it and archive xpilot-meta-classic, or drop it

Later
- [ ] UDP sunset by the end of 2027: announcement bot for legacy servers, TCP 4401 notice for legacy clients, then retire raw-UDP registration

## 4. Servers and ops

Repos: xpilot-infra (private), [xpilot-classic](https://github.com/xpilot-org/xpilot-classic)

Shipped
- [x] game1 Classic 4.5.5 and TNG 5.1 servers, digest-pinned images, UFW
- [x] Patched and rebooted onto kernel 5.15.0-208 on 2026-12-15 ([xpilot-infra#2](https://github.com/xpilot-org/xpilot-infra/issues/2))
- [x] Watchdog restarts game1 servers that stop reporting to the meta ([xpilot-infra#1](https://github.com/xpilot-org/xpilot-infra/issues/1))

Next
- [ ] Unattended security upgrades with a weekly reboot window
- [ ] Pin `xpilot-edge` by digest (it runs `:latest`)
- [ ] Tournament play-test of the Classic image
- [ ] Pulumi tidy: UFW cleanup, remove old `.bak` compose files
- [ ] Group the dependabot PRs across repos and merge them in one pass

Later
- [ ] xpilot.org Google Workspace cleanup (tied to the DNS migration)

## 5. Community: site, onboarding, players

Repo: [xpilot.org](https://github.com/xpilot-org/xpilot.org)

Shipped
- [x] www.xpilot.org back up, with the [Modern XPilot](https://www.xpilot.org/modern/) explainer

Next
- [ ] A regular, scheduled game night on game1
- [ ] Remove the outdated xpilot.io touch-controls line from www
- [ ] Org avatar and pinned repos on GitHub

## Decisions

- **Renderer:** stay on Canvas2D. The renderer sits behind a swappable `Renderer` interface. Revisit PixiJS/WebGL/WebGPU only if profiling on phones or mid-range laptops shows dropped frames, or if we want effects Canvas2D can't do.
- **Game engine (Godot, Unity, Wicked):** not for the web client. Revisit only for a native or Steam app as a separate goal, as a second client on the same protocols.
- **Raw-UDP meta:** retired by the end of 2027; meta stays stateless (no nickname database).
