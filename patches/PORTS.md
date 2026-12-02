# XPilot ports and forks: inventory and upgrade paths

> Part of [`xpilot-web`](../README.md). Surveyed 1 December 2026 from public
> GitHub repositories and the live meta directory. This is a **working
> inventory for preparing adoption**; nothing here has been offered upstream,
> no pull requests are open, and no maintainer has been contacted.

## Upgrade paths

Every server family can take any of these, in order of effort:

| # | Path | What the maintainer or operator does | Status |
| --- | --- | --- | --- |
| 1 | **HTTPS meta patch** | Apply one reference patch ([`patches/`](README.md)); the server also registers with `meta.xpilot.org` and `meta2.xpilot.org` over HTTPS next to the classic UDP report | Ready for Classic, NG, TNG, Infinity (build-verified, see [`tools/verify-patches.sh`](tools/verify-patches.sh)) |
| 2 | **`xpilot-edge` sidecar** | Run [`sidecar/`](../sidecar) next to the server (Docker or a binary) and publish `XPILOT_WEBTRANSPORT_URL` / `_CERT_HASH` / `XPILOT_WEBSOCKET_URL`: browsers join with **zero C changes** | Ready; runs on `game1.xpilot.org` |
| 3 | **Native WebTransport / WebSocket** | C/C++ servers link **`libxpilot_edge`** ([C header](../sidecar/include/xpilot_edge.h), [glue](webtransport/common)); JS/TS/other servers implement the [documented framing](../protocols/TRANSPORT-PROTOCOL.md) natively | Scaffolded and tested here; see [`webtransport/`](webtransport/README.md). **Not yet applied to any server tree** |

Paths 1 and 2 are independent of 3 and never require it. Path 3 removes the
second process and the extra port in the operator's firewall story; it does not
change what the browser sees.

## Inventory

"Join ▾" is the *Join* menu on [play.xpilot.org](https://play.xpilot.org):
**XPilot JS** is the default Join button; the menu additionally offers the
original **Classic 4.5.5**, **XPilot NG 4.7.3** and **BloodsPilot 1.4.0**
clients, built from source and run in Linux/WASM
([`xpilot-play`](https://github.com/xpilot-org/xpilot-play)).

### Families that speak the XPilot protocol (paths 1–3 apply)

| Port / fork | Repo | Language | Last push | Role | Network and meta today | Maintainer(s) | In Join ▾? | Recommended path |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **Classic 4.5.5** | [`xpilot-org/xpilot-classic`](https://github.com/xpilot-org/xpilot-classic) | C | active (XPilot org) | server + client | UDP contact `15345` plus per-player UDP ports (`clientPortStart`/`End`); meta: UDP `5500` report, TCP `4400–4401` queries | XPilot org (Bjørn Stabell, co-authors) | Yes: Classic 4.5.5 (Linux/WASM) and XPilot JS | 1 [`classic-4.5.5-https-meta.patch`](classic-4.5.5-https-meta.patch) (+ [`modern-toolchain`](classic-4.5.5-modern-toolchain.patch)) → 2 sidecar (running today) → 3 `libxpilot_edge` ([guide](webtransport/c-servers.md)). We own this tree, so this is the first place to land native WebTransport |
| **XPilot NG 4.7.3** (and C++ variant) | [`ksoderbl/xpilot-ng`](https://github.com/ksoderbl/xpilot-ng) (GitHub mirror of the SourceForge CVS; CMake port), [`ksoderbl/xpilot-ng-cpp`](https://github.com/ksoderbl/xpilot-ng-cpp) | C / C++ | 7 Jun 2026 / 11 Oct 2026 | server + client | Classic-style UDP, polygon maps; meta as Classic (UDP `5500`, once-at-start DNS) | Kristian Söderblom (`ksoderbl`, active in 2026). Upstream NG itself frozen since 4 Mar 2010 | Yes: XPilot NG 4.7.3 (Linux/WASM) and XPilot JS | 1 [`ng-https-meta.patch`](ng-https-meta.patch) (also re-resolves meta DNS daily) → 2 sidecar → 3 `libxpilot_edge` ([guide](webtransport/c-servers.md)); the C++ tree uses the same C ABI |
| NG packagings | [`qrb7xc/xpilot-ng`](https://github.com/qrb7xc/xpilot-ng) (Xcode/macOS work, 3 Oct 2026); Fedora `xpilot-ng` 4.7.3 | C | 3 Oct 2026 | package / port | Same as NG | Jens Krüger (`qrb7xc`); Hans de Goede (Fedora packager, not an upstream maintainer) | n/a | 1 only (the NG patch applies as a distro or Xcode-tree patch); 2/3 are the operator's choice |
| **XPilot TNG 5.1.0** | [`birgander2/XPilot-TNG`](https://github.com/birgander2/XPilot-TNG) (CMake, SDL3, Smartbots) | C | 28 Nov 2026 | server + client | Classic-family UDP, already single-contact-port friendly; meta as Classic, no IPv6 because of the IPv4 metaserver | Andreas Reigber (`birgander2`) | Not separately: joined through the NG client or XPilot JS | 1 [`tng-https-meta.patch`](tng-https-meta.patch) (CMake `META_HTTPS`, on by default) → 2 sidecar (`game1.xpilot.org:15346` runs TNG behind it) → 3 `libxpilot_edge` |
| **XPilot Infinity 5.4.0** | [`kekyo/xpilot-infinity`](https://github.com/kekyo/xpilot-infinity) (SDL3 / OpenGL 3.3 / OpenAL; server also builds to WASM/Node) | C (+ Node/WASM host) | 27 Oct 2026 | server + client | **UDP `15345`, TCP `15346`, and WebSocket `15347`** (`/xpilot`, `xpilot-infinity-v1`) in one process; meta UDP sent from each listener's port, one record per listener | Kouji Matsui (`kekyo`) | No: servers join via XPilot JS over WSS; the desktop client is not offered in Join ▾ | 1 [`infinity-https-meta-and-multiorigin.patch`](infinity-https-meta-and-multiorigin.patch) (also `-webOrigin` list and `-metaWebsocketUrl`). WebSocket is **already native**; WebTransport is optional via the sidecar, or `libxpilot_edge` in the native C build (not the Node/WASM host). See the [non-C guide](webtransport/non-c-forks.md) |
| **BloodsPilot 1.4.0** (and C++ variant) | [`ksoderbl/bloodspilot-clients`](https://github.com/ksoderbl/bloodspilot-clients), [`-cpp`](https://github.com/ksoderbl/bloodspilot-clients-cpp) | C / C++ | 9 Apr 2026 / 21 Jul 2026 | **client only** (classic protocol; no servers of its own) | Classic UDP game protocol; server list from the classic meta | Kristian Söderblom; historical authors Peter Majorin and Piotr Kamisiński | Yes: BloodsPilot 1.4.0 (Linux/WASM) | No server patch applies. Client side: `meta_https_fetch_servers()` in [`common/meta_https.c`](common/meta_https.c) lists servers from `/v1/servers.json` with `meta`→`meta2` failover (**not yet wired into any client's server browser**). Browser play uses XPilot JS |

### Independent projects (own protocols; listing only)

These are **not** drop-in NG/Classic servers, so paths 2–3 do not apply
unless the maintainer wants it. The useful offer is a listing and, optionally,
an HTTPS meta heartbeat from the [spec](../protocols/HTTPS-API.md).

| Project | Repo | Language | Last push | Transport / notes | Maintainer | In Join ▾? | Recommended path |
| --- | --- | --- | --- | --- | --- | --- | --- |
| jxpilot | [`awkay/jxpilot`](https://github.com/awkay/jxpilot) | Java (LWJGL) | 25 Oct 2026 | Own server with its own UDP protocol; the client also joins original 4.5.5 servers. No meta registration documented in the README | Tony Kay (`awkay`) | No | Heartbeat to the HTTPS meta from the Java server (plain HTTPS POST per the spec). A jxpilot server's own protocol is not understood by XPilot JS, so the sidecar would carry its UDP but nothing in the browser could play it. Its **client** joining 4.5.5 servers is already covered by path 1/2 on the server side |
| xpilot.io | [`mpdairy/xpilot.io`](https://github.com/mpdairy/xpilot.io) | Rust + WASM | 1 May 2026 | Browser-native: WebRTC DataChannel to its own server; own protocol | Matt Parker (`mpdairy`) | No (listed on www.xpilot.org as its own game) | Nothing transport-related. Optional: HTTPS heartbeat so rooms show in the lobby |
| xpilot-arcade | [`jmarlett93/xpilot-arcade`](https://github.com/jmarlett93/xpilot-arcade) | TypeScript (planning; no code yet) | 30 Nov 2026 | Browser-first; runs standalone or as a container; uses Infinity as the reference | John Marlett (`jmarlett93`) | No | Greenfield: adopt the HTTPS heartbeat and the `[u16be port][payload]` WebSocket framing from the start ([non-C guide](webtransport/non-c-forks.md)) |
| ypilot | [`aweussom/ypilot`](https://github.com/aweussom/ypilot) | C++ (WebGL front end) | 3 Aug 2026 | Own implementation ("re-inventing XPilot/Turboraketti"); protocol not verified | Tommy Leonhardsen (`aweussom`) | No | Listing only until its protocol is known |
| ex_pilot | [`jaman/ex_pilot`](https://github.com/jaman/ex_pilot) | Elixir | 12 Oct 2026 | Terminal / SSH / browser / desktop; own protocol not verified | Jarius Jenkins (`jaman`) | No | Listing only |
| XPilot remake (.NET) | [`yngveerlandsen/XPilot`](https://github.com/yngveerlandsen/XPilot) | C# (MIT) | 9 Oct 2026 | Own game ("play against bots or online"); protocol not verified | Yngve Erlandsen (`yngveerlandsen`) | No | Listing only |

Not listed because they are unrelated or not active: `onemiless/xpilot`
(a Tesla fork), `xhqing/XPilot`, `xpilot-project/*` (the flight-sim "xPilot"),
`russellkosovsky/xpilot_AI` (C, a bot experiment rather than a port), and the SourceForge-era Classic/NG/BloodsPilot
trees that the repos above supersede.

### Live public servers

[`xpilot-meta`](https://github.com/xpilot-org/xpilot-meta) lists about 19
servers (Classic 4.5.4/4.5.5, NG 4.7.3, TNG 5.1.0, Infinity 5.4.0). Of those
only `game1.xpilot.org` advertises `transports` today (via the sidecar). Their
operators can take paths 1 and 2 without any upstream change; most operators
are unidentified and have **not** been contacted.

## Gaps this inventory makes explicit

* **No native WebTransport exists in any server tree yet.** `libxpilot_edge`
  is a scaffold with tests; applying it to a tree is a per-family patch that
  will be built and verified before it is offered.
* **No client patch for HTTPS server lists.** Only `xpilot-js` uses the API.
* **Join ▾ gaps:** Infinity's desktop client and TNG's own client are not in
  the menu (they connect through XPilot JS or the NG client). Offering to add a
  maintainer's client is a decision for the maintainer *and* a packaging task
  in `xpilot-play` (see the outreach drafts).
