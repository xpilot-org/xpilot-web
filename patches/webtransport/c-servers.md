# Embedding `libxpilot_edge` in C / C++ servers

Applies to Classic 4.5.5, XPilot NG 4.7.3, XPilot TNG 5.1.0, and the C++
variant of NG. **This is a guide, not a
tested patch**: the library and the glue are tested
([overview](README.md#what-is-in-the-repo-today)); the per-server hooks below
are written from the pinned upstream sources but not yet compiled into a
server. Everything stays in `xpilot-web`; no upstream PR is open.

## 1. Build the library

```sh
cd xpilot-web/sidecar
scripts/build-libxpilot-edge.sh        # needs a Rust toolchain (rust-toolchain.toml)
# -> dist/libxpilot_edge.a  dist/libxpilot_edge.so  dist/include/xpilot_edge.h
```

Link statically with `-lxpilot_edge -lpthread -ldl -lm`. A distro package can
build it from this source tree the same way it builds the `xpilot-edge`
binary; the C server needs no Rust at build time if it is given the prebuilt
`.a` and header.

## 2. Add the glue

Copy [`common/xpilot_edge_embed.h`](common/xpilot_edge_embed.h) and
[`xpilot_edge_embed.c`](common/xpilot_edge_embed.c) next to the server's
`metaserver.c` (like `meta_https.c`, they are GPL-2.0-or-later and
dependency-free apart from the library). Three call sites:

```c
/* server.c, right after Meta_init():                       */
static xedge_embed *edge;
...
    edge = xedge_embed_start(Server.host, /* GAME_ADDR */ serverAddr,
                             /* GAME_PORTS */ port_spec);   /* NULL unless XPILOT_EDGE=1 */

/* metaserver.c, where the HTTPS heartbeat is built (the hb struct from
 * patches/*-https-meta.patch), just before meta_https_heartbeat(&hb): */
    char wt[128], hash[64], ws[128];
    if (xedge_embed_transports(edge, wt, sizeof wt, hash, sizeof hash, ws, sizeof ws) == 0) {
        hb.webtransport_url = wt;
        hb.cert_hash_sha256 = hash;   /* re-read every heartbeat: the cert rotates */
        hb.websocket_url    = ws;
    }

/* server.c, right before Meta_gone():                      */
    xedge_embed_stop(edge);
```

Notes on the three values the server must supply:

| Value | Classic | NG | TNG |
| --- | --- | --- | --- |
| `public_host` | `Server.host` (what the UDP meta already reports) | same | same |
| `game_addr` | the address the server binds (`serverHost` / `-serverHost`); `127.0.0.1` if it binds all interfaces | same | same |
| `game_ports` | `contactPort` plus `clientPortStart`–`clientPortEnd` when set | same (`options.clientPortStart`/`End`) | `contactPort` only (TNG has no per-client port range) |

Build the `port_spec` string with `snprintf(spec, sizeof spec, "%d,%d-%d", contactPort, clientPortStart, clientPortEnd)` (or just `"%d"` when no range is set).

## 3. Hook points in the pinned upstream trees

Found with `grep` in the clones that `tools/verify-patches.sh` builds
(commits in [`../README.md`](../README.md#reference-patches-https-meta-for-every-xpilot-server-family)):

| Family | Start (after) | Stop (before) | Heartbeat hook |
| --- | --- | --- | --- |
| Classic `d64906a` | `src/server/server.c:188` `Meta_init()` | `server.c:323` `Meta_gone()` | `metaserver.c` `Meta_update`, after the HTTPS-meta patch |
| NG `058b50d` | `server.c:161` | `server.c:354` | same |
| TNG `9afa711` | `server.c:163` | `server.c:368` | same |

Line numbers are for the commits above (after the HTTPS-meta patch is
applied they shift by a few lines). The shape is identical in all three.

Build system: add the include directory for `xpilot_edge.h`, the
`xpilot_edge_embed.c` source, and `-lxpilot_edge -lpthread -ldl -lm`, guarded
the same way as the HTTPS meta patch (`-DXPILOT_NO_EDGE` / a CMake option /
`./configure --without-edge`) so builds without the library keep working. Make
the glue an empty translation unit under that define, exactly as
`meta_https.c` does with `XPILOT_NO_META_HTTPS`.

## 4. Operator view

```sh
XPILOT_EDGE=1 XPILOT_EDGE_CERT_DIR=/var/lib/xpilots \
  xpilots -map ... -reportMeta          # one process; open 4433/tcp and 4433/udp
```

The browser path is unchanged from the sidecar: `play.xpilot.org` reads
`transports` from the meta directory and joins via `serverCertificateHashes`.
If `XPILOT_EDGE` is unset the server behaves exactly as before.

## 5. Why not just call `sendto`/`recvfrom` from the game loop?

Possible later, and the ABI leaves room for it. It is not in v0 because
QUIC/HTTP3 and TLS need their own event loop and threads; keeping them behind a
C ABI means the game loop's single-threaded assumptions (which every one of
these servers makes) are never touched. The cost is one loopback UDP hop per
packet, the same as the sidecar.

## 6. Checklist before offering this to a maintainer

- [ ] Native-edge patch for the family builds with and without the library
- [ ] `xpilots` + embedded edge joined from XPilot JS over WebTransport and WSS against a live build (not only unit tests)
- [ ] Clean shutdown (`xpe_stop`) with an open browser session
- [ ] Certificate rotation observed across a heartbeat (hash in `servers.json` changes with the cert)
- [ ] Packaging note: Rust needed to *build* the library; the `.a` is the only link-time dependency of the server
