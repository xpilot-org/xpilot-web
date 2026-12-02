/*
 * xpilot_edge.h - C API of libxpilot_edge, the embeddable xpilot-edge.
 *
 * Runs the XPilot WebTransport + WebSocket edge (see
 * protocols/TRANSPORT-PROTOCOL.md) inside a C/C++ game server's own process,
 * so browsers can reach the server without a separate sidecar. The wire
 * protocol is unchanged: the edge forwards `[u16be port][payload]` frames to
 * the server's UDP contact/login ports on GAME_ADDR, exactly like the
 * standalone `xpilot-edge` binary.
 *
 * Build the library (it is NOT part of the default sidecar build):
 *
 *     cd sidecar && scripts/build-libxpilot-edge.sh
 *
 * which produces dist/libxpilot_edge.a, dist/libxpilot_edge.so and this header.
 *
 * Link: -lxpilot_edge -lpthread -ldl -lm   (static; glibc)
 *
 * Conventions
 *   - Strings are NUL-terminated UTF-8; output buffers are always
 *     NUL-terminated when their length is > 0.
 *   - Functions never unwind a Rust panic into C; they return an error code
 *     or NULL instead.
 *   - The edge runs on its own background threads (2 workers). It never
 *     touches the host's game loop, signals, or stdout. Diagnostics use the
 *     Rust `tracing` facade and are silent unless the host embeds a subscriber
 *     (the standalone binary does; this library does not).
 *   - Configuration keys are the same names as the sidecar's environment
 *     variables (see sidecar/README.md#configuration). Common ones:
 *       GAME_HOST   public hostname of this server (certificate SAN, /info)
 *       GAME_ADDR   address the server's UDP sockets listen on
 *                   (127.0.0.1 only if the server really binds loopback)
 *       GAME_PORTS  e.g. "15345" or "15345,15346-15360" (contact + client
 *                   ports; must match -clientPortStart/-clientPortEnd)
 *       PORT        TCP+UDP port for HTTPS/WSS/WebTransport (default 4433)
 *       BIND        listen address (default 0.0.0.0)
 *       ALLOWED_ORIGINS  default "https://play.xpilot.org"
 *       CERT_DIR    persist the 13-day self-signed certificate
 *       TLS_CERT_PEM / TLS_KEY_PEM  optional CA certificate for WSS only
 *       MAX_SESSIONS, MAX_PER_IP, IDLE_SECS, PPS, BPS, MAX_DGRAM
 *   - Do not call from inside a tokio runtime thread.
 *
 * Status: reference scaffold. The ABI may change before a 1.0 tag; check
 * xpe_version().
 *
 * License: GPL-2.0-only (same as xpilot-edge).
 */
#ifndef XPILOT_EDGE_H
#define XPILOT_EDGE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define XPE_OK          0
#define XPE_ERR_ARG    (-1)  /* NULL / invalid argument                 */
#define XPE_ERR_BUFFER (-2)  /* output buffer too small                 */
#define XPE_ERR_PANIC  (-3)  /* internal error (panic caught)           */
#define XPE_ERR_FRAME  (-4)  /* malformed [port][payload] frame         */

/* Opaque handles. */
typedef struct XpeConfig xpe_config;
typedef struct XpeEdge   xpe_edge;

/* Library version (the xpilot-edge crate version). Static string. */
const char *xpe_version(void);

/* ---- configuration ---------------------------------------------------- */

/* New empty configuration (all defaults). Free with xpe_config_free(). */
xpe_config *xpe_config_new(void);
void        xpe_config_free(xpe_config *cfg);          /* NULL is a no-op */

/* Set one setting, e.g. xpe_config_set(cfg, "GAME_PORTS", "15345").
 * Values are validated by xpe_start(). Returns XPE_OK or XPE_ERR_ARG. */
int xpe_config_set(xpe_config *cfg, const char *key, const char *value);

/* ---- lifecycle -------------------------------------------------------- */

/* Validate cfg, bind TCP+UDP and start serving on background threads.
 * Returns NULL on failure; if err != NULL a message is written to it.
 * cfg is not consumed. */
xpe_edge *xpe_start(const xpe_config *cfg, char *err, size_t errlen);

/* TCP/UDP port actually bound (useful with PORT=0). 0 for NULL. */
uint16_t xpe_port(const xpe_edge *edge);

/* Browser sessions currently open. */
size_t xpe_session_count(const xpe_edge *edge);

/* Current WebTransport certificate hash: standard Base64 of the SHA-256 of
 * the leaf certificate DER (the browser's serverCertificateHashes value and
 * the heartbeat `transports.certHashSha256` field). The certificate rotates
 * roughly every 12 days: re-read it before each heartbeat. 45 bytes suffice.
 * Returns XPE_OK, XPE_ERR_BUFFER or XPE_ERR_ARG. */
int xpe_cert_hash_b64(const xpe_edge *edge, char *buf, size_t len);

/* Stop, wait (bounded ~5 s) and free the handle. NULL is a no-op. */
void xpe_stop(xpe_edge *edge);

/* ---- framing helpers (optional; for hosts that bridge frames themselves) */

/* Parse [u16be port][payload]. On XPE_OK, *port_out is the port and
 * *offset_out the payload offset (always 2). XPE_ERR_FRAME for short,
 * oversized (> max_payload + 2), or port-0 input. */
int xpe_frame_split(const uint8_t *buf, size_t len, size_t max_payload,
                    uint16_t *port_out, size_t *offset_out);

/* Write [u16be port][payload] into out. Returns the frame length, or 0 if
 * out_len < payload_len + 2 or an argument is invalid. */
size_t xpe_frame_prepend(uint16_t port, const uint8_t *payload,
                         size_t payload_len, uint8_t *out, size_t out_len);

#ifdef __cplusplus
}
#endif

#endif /* XPILOT_EDGE_H */
