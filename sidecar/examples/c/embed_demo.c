/*
 * embed_demo.c - smallest possible host for libxpilot_edge.
 *
 * Starts the edge in-process next to a (pretend) XPilot server, prints the
 * port and WebTransport certificate hash, optionally serves for N seconds,
 * then stops. Used by scripts/test-c-embed.sh as a smoke test.
 *
 *   cc -I dist/include examples/c/embed_demo.c dist/libxpilot_edge.a \
 *      -lpthread -ldl -lm -o embed_demo
 *   GAME_HOST=example.org ./embed_demo [seconds]
 */
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
#include "xpilot_edge.h"

int main(int argc, char **argv)
{
    const char *host = getenv("GAME_HOST");
    int seconds = argc > 1 ? atoi(argv[1]) : 0;
    char err[256], hash[64];

    xpe_config *cfg = xpe_config_new();
    xpe_config_set(cfg, "GAME_HOST", host ? host : "localhost");
    xpe_config_set(cfg, "GAME_ADDR", "127.0.0.1");
    xpe_config_set(cfg, "GAME_PORTS", "15345,15346");
    xpe_config_set(cfg, "BIND", "127.0.0.1");
    xpe_config_set(cfg, "PORT", getenv("PORT") ? getenv("PORT") : "0");

    xpe_edge *edge = xpe_start(cfg, err, sizeof err);
    xpe_config_free(cfg);
    if (!edge) {
        fprintf(stderr, "xpe_start failed: %s\n", err);
        return 1;
    }
    if (xpe_cert_hash_b64(edge, hash, sizeof hash) != XPE_OK) {
        fprintf(stderr, "no cert hash\n");
        xpe_stop(edge);
        return 1;
    }
    printf("libxpilot_edge %s port=%u certHashSha256=%s\n",
           xpe_version(), (unsigned)xpe_port(edge), hash);
    fflush(stdout);

    uint8_t frame[16];
    const uint8_t payload[3] = {1, 2, 3};
    size_t n = xpe_frame_prepend(15346, payload, sizeof payload, frame, sizeof frame);
    uint16_t port; size_t off;
    if (n != 5 || xpe_frame_split(frame, n, 2048, &port, &off) != XPE_OK ||
        port != 15346 || off != 2) {
        fprintf(stderr, "frame helper mismatch\n");
        xpe_stop(edge);
        return 1;
    }

    if (seconds > 0)
        sleep((unsigned)seconds);
    printf("sessions=%zu\n", xpe_session_count(edge));
    xpe_stop(edge);
    puts("stopped cleanly");
    return 0;
}
