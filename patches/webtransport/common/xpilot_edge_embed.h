/*
 * xpilot_edge_embed.h -- 40-line glue between a C XPilot server and
 * libxpilot_edge (sidecar/include/xpilot_edge.h).
 *
 * What it does for a server:
 *   1. Starts the embedded WebTransport/WSS edge on a background thread when
 *      the operator opts in (XPILOT_EDGE=1 or -webTransport in a patched
 *      server), using the server's own public host and UDP port range.
 *   2. Fills the HTTPS-meta `transports` fields for every heartbeat, with the
 *      CURRENT certificate hash. The WebTransport certificate rotates about
 *      every 12 days, so the hash must be re-read on each heartbeat; the
 *      pointer-free xedge_embed_transports() does that.
 *   3. Stops the edge on clean shutdown.
 *
 * It is deliberately independent of meta_https.h (patches/common) so a server
 * can use either half alone; xedge_embed_transports() just fills the three
 * strings that meta_https_heartbeat() accepts in meta_https_heartbeat.{webtransport_url,
 * cert_hash_sha256,websocket_url}.
 *
 * Copyright (C) 2026 XPilot contributors.
 * SPDX-License-Identifier: GPL-2.0-or-later
 *
 * Environment (all optional; checked by xedge_embed_start()):
 *   XPILOT_EDGE=1            enable (anything else: stay disabled, return NULL)
 *   XPILOT_EDGE_PORT=4433    TCP+UDP port (default 4433)
 *   XPILOT_EDGE_BIND=...     listen address (default 0.0.0.0)
 *   XPILOT_EDGE_CERT_DIR=... persist the self-signed certificate
 *   XPILOT_EDGE_ORIGINS=...  allowed browser origins (default play.xpilot.org)
 */
#ifndef XPILOT_EDGE_EMBED_H
#define XPILOT_EDGE_EMBED_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct xedge_embed xedge_embed;

/*
 * public_host : DNS name browsers use for this server (same as the meta
 *               `host`); used for the certificate SAN and advertised URLs.
 * game_addr   : address the server's UDP sockets listen on ("127.0.0.1" only
 *               if the server really binds loopback).
 * game_ports  : e.g. "15345" or "15345,15346-15360": the contact port plus
 *               the -clientPortStart/-clientPortEnd range.
 * Returns NULL when disabled (XPILOT_EDGE != 1) or on error (message on
 * stderr). Never fatal: the game keeps running without browser transports.
 */
xedge_embed *xedge_embed_start(const char *public_host, const char *game_addr,
                               const char *game_ports);

/*
 * Fill the advertised transports for the next heartbeat. Each buffer is
 * NUL-terminated; returns 0 on success, -1 when e is NULL or a buffer is too
 * small (buffers are then set to "", which advertises nothing). 128/64/128
 * bytes are enough for normal host names.
 */
int xedge_embed_transports(const xedge_embed *e, char *wt_url, size_t wt_len,
                           char *hash, size_t hash_len, char *ws_url,
                           size_t ws_len);

/* Browser sessions currently connected through the embedded edge. */
size_t xedge_embed_sessions(const xedge_embed *e);

/* Stop and free. NULL is a no-op. */
void xedge_embed_stop(xedge_embed *e);

#ifdef __cplusplus
}
#endif

#endif /* XPILOT_EDGE_EMBED_H */
