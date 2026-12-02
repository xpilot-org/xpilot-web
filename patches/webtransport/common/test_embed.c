/* Tests xpilot_edge_embed against the real libxpilot_edge. */
#undef NDEBUG
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "xpilot_edge_embed.h"

int main(void)
{
    char wt[128], hash[64], ws[128], small[4];
    xedge_embed *e;

    /* disabled unless opted in */
    unsetenv("XPILOT_EDGE");
    assert(xedge_embed_start("example.org", "127.0.0.1", "15345") == NULL);
    assert(xedge_embed_transports(NULL, wt, sizeof wt, hash, sizeof hash, ws, sizeof ws) == -1);
    assert(wt[0] == 0 && hash[0] == 0 && ws[0] == 0);
    xedge_embed_stop(NULL);

    setenv("XPILOT_EDGE", "1", 1);
    setenv("XPILOT_EDGE_PORT", "0", 1);
    setenv("XPILOT_EDGE_BIND", "127.0.0.1", 1);
    e = xedge_embed_start("example.org", "127.0.0.1", "15345,15346-15350");
    assert(e);
    assert(xedge_embed_transports(e, wt, sizeof wt, hash, sizeof hash, ws, sizeof ws) == 0);
    assert(strncmp(wt, "https://example.org:", 20) == 0);
    assert(strstr(wt, "/udp") != NULL);
    assert(strncmp(ws, "wss://example.org:", 18) == 0);
    assert(strlen(hash) == 44 && hash[43] == '=');
    assert(xedge_embed_sessions(e) == 0);
    printf("%s\n%s\n%s\n", wt, ws, hash);
    /* too-small buffer advertises nothing */
    assert(xedge_embed_transports(e, small, sizeof small, hash, sizeof hash, ws, sizeof ws) == -1);
    assert(small[0] == 0);
    xedge_embed_stop(e);

    /* a bad game_ports spec fails soft */
    assert(xedge_embed_start("example.org", "127.0.0.1", "bogus") == NULL);
    puts("test_embed: OK");
    return 0;
}
