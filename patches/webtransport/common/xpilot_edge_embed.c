/* See xpilot_edge_embed.h. SPDX-License-Identifier: GPL-2.0-or-later */
#include "xpilot_edge_embed.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "xpilot_edge.h"

struct xedge_embed {
    xpe_edge *edge;
    char host[256];
};

static const char *env_or(const char *name, const char *dflt)
{
    const char *v = getenv(name);
    return (v && *v) ? v : dflt;
}

xedge_embed *xedge_embed_start(const char *public_host, const char *game_addr,
                               const char *game_ports)
{
    const char *on = getenv("XPILOT_EDGE");
    xpe_config *cfg;
    xedge_embed *e;
    char err[256];
    const char *dir;

    if (!on || strcmp(on, "1") != 0)
        return NULL;
    if (!public_host || !*public_host || strlen(public_host) >= sizeof(e->host)) {
        fprintf(stderr, "xpilot-edge: invalid public host\n");
        return NULL;
    }
    e = calloc(1, sizeof *e);
    cfg = xpe_config_new();
    if (!e || !cfg) {
        free(e);
        xpe_config_free(cfg);
        return NULL;
    }
    strcpy(e->host, public_host);
    xpe_config_set(cfg, "GAME_HOST", public_host);
    xpe_config_set(cfg, "GAME_ADDR", game_addr && *game_addr ? game_addr : "127.0.0.1");
    xpe_config_set(cfg, "GAME_PORTS", game_ports && *game_ports ? game_ports : "15345");
    xpe_config_set(cfg, "PORT", env_or("XPILOT_EDGE_PORT", "4433"));
    xpe_config_set(cfg, "BIND", env_or("XPILOT_EDGE_BIND", "0.0.0.0"));
    if ((dir = getenv("XPILOT_EDGE_CERT_DIR")) && *dir)
        xpe_config_set(cfg, "CERT_DIR", dir);
    if ((dir = getenv("XPILOT_EDGE_ORIGINS")) && *dir)
        xpe_config_set(cfg, "ALLOWED_ORIGINS", dir);

    e->edge = xpe_start(cfg, err, sizeof err);
    xpe_config_free(cfg);
    if (!e->edge) {
        fprintf(stderr, "xpilot-edge: disabled, start failed: %s\n", err);
        free(e);
        return NULL;
    }
    fprintf(stderr, "xpilot-edge: embedded WebTransport/WSS edge on port %u\n",
            (unsigned)xpe_port(e->edge));
    return e;
}

int xedge_embed_transports(const xedge_embed *e, char *wt_url, size_t wt_len,
                           char *hash, size_t hash_len, char *ws_url,
                           size_t ws_len)
{
    unsigned port;
    int a, b;

    if (wt_url && wt_len) wt_url[0] = 0;
    if (hash && hash_len) hash[0] = 0;
    if (ws_url && ws_len) ws_url[0] = 0;
    if (!e || !e->edge || !wt_url || !hash || !ws_url)
        return -1;
    port = xpe_port(e->edge);
    if (xpe_cert_hash_b64(e->edge, hash, hash_len) != XPE_OK) {
        hash[0] = 0;
        return -1;
    }
    a = snprintf(wt_url, wt_len, "https://%s:%u/udp", e->host, port);
    b = snprintf(ws_url, ws_len, "wss://%s:%u/udp", e->host, port);
    if (a < 0 || (size_t)a >= wt_len || b < 0 || (size_t)b >= ws_len) {
        wt_url[0] = hash[0] = ws_url[0] = 0;
        return -1;
    }
    return 0;
}

size_t xedge_embed_sessions(const xedge_embed *e)
{
    return e && e->edge ? xpe_session_count(e->edge) : 0;
}

void xedge_embed_stop(xedge_embed *e)
{
    if (!e)
        return;
    xpe_stop(e->edge);
    free(e);
}
