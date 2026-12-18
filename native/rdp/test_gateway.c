/* Unit tests for our FreeRDP 3.34.2 patch. Compile only with test_gateway.sh.
 * Two in-memory BIOs stand in for the already authenticated HTTPS streams. */
#include <assert.h>
#include "rdg.c"

static void check_close(rdpContext *ctx, int state, BOOL websocket, BOOL negotiated)
{
    BIO *peer = NULL;
    rdpTls out = { .context = ctx };
    assert(BIO_new_bio_pair(&out.bio, 0, &peer, 0) == 1);
    rdpRdg rdg = { .context = ctx, .tlsIn = websocket ? NULL : &out, .tlsOut = &out,
                   .state = state, .httpReady = negotiated };
    InitializeCriticalSection(&rdg.writeSection);
    rdg.transferEncoding.isWebsocketTransport = websocket;
    rdg.transferEncoding.websocket = websocket_context_new();
    rdg.transferEncoding.httpTransferEncoding = TransferEncodingIdentity;
    assert(rdg.transferEncoding.websocket);

    if (state == RDG_CLIENT_STATE_OPENED) {
        /* A target driver failure must still close the outer channel. */
        const BYTE response[] = { 0x82, 12, PKT_TYPE_CLOSE_CHANNEL_RESPONSE, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0 };
        const int offset = websocket ? 0 : 2;
        const int size = (int)sizeof(response) - offset;
        assert(BIO_write(peer, response + offset, size) == size);
    }
    assert(BIO_shutdown_wr(peer) == 1);
    rdg_disconnect_channel(&rdg);
    BYTE buf[64];
    size_t n = BIO_ctrl_pending(peer);
    assert(n < sizeof(buf));
    if (n)
        assert(BIO_read(peer, buf, (int)n) == (int)n);
    size_t pos = 0;
    if (state == RDG_CLIENT_STATE_OPENED) {
        assert(rdg.state == RDG_CLIENT_STATE_CLOSED);
        if (websocket) {
            assert(n >= 18 && buf[0] == 0x82 && buf[1] == (0x80 | 12));
            assert((buf[6] ^ buf[2]) == PKT_TYPE_CLOSE_CHANNEL);
            pos = 18;
        } else {
            assert(n >= 17 && !memcmp(buf, "C\r\n", 3) && buf[3] == PKT_TYPE_CLOSE_CHANNEL);
            pos = 17;
        }
    }
    if (!negotiated)
        assert(n == 0);
    else if (websocket) {
        assert(n == pos + 8 && buf[pos] == 0x88 && buf[pos + 1] == 0x82);
        assert((buf[pos + 6] ^ buf[pos + 2]) == 3 && (buf[pos + 7] ^ buf[pos + 3]) == 232);
    } else {
        assert(n == pos + 5 && !memcmp(buf + pos, "0\r\n\r\n", 5));
    }
    assert(freerdp_get_last_error(ctx) == FREERDP_ERROR_CLOSE_STACK_ON_DRIVER_FAILURE);
    websocket_context_free(rdg.transferEncoding.websocket);
    DeleteCriticalSection(&rdg.writeSection);
    BIO_free(peer);
    BIO_free(out.bio);
}

int main(void)
{
    freerdp *rdp = freerdp_new();
    assert(rdp && freerdp_context_new(rdp));
    rdpContext *ctx = rdp->context;
    freerdp_set_last_error(ctx, FREERDP_ERROR_CLOSE_STACK_ON_DRIVER_FAILURE);
    for (int ws = 0; ws <= 1; ++ws) {
        check_close(ctx, RDG_CLIENT_STATE_INITIAL, ws, FALSE);
        for (int state = RDG_CLIENT_STATE_HANDSHAKE; state <= RDG_CLIENT_STATE_OPENED; ++state)
            check_close(ctx, state, ws, TRUE);
        check_close(ctx, RDG_CLIENT_STATE_CLOSED, ws, TRUE);
    }
    puts("PASS channel and HTTP closure before, during and after login, including target failure");

    /* No gateway response at all after the upgrade. Bound just this packet. */
    freerdp_set_last_error(ctx, FREERDP_ERROR_SUCCESS);
    assert(freerdp_settings_set_uint32(ctx->settings, FreeRDP_GatewayResponseTimeout, 100));
    BIO *peer = NULL;
    rdpTls out = { .context = ctx };
    assert(BIO_new_bio_pair(&out.bio, 0, &peer, 0) == 1);
    rdpRdg rdg = { .context = ctx, .tlsOut = &out };
    rdg.transferEncoding.httpTransferEncoding = TransferEncodingIdentity;
    UINT64 start = GetTickCount64();
    assert(!rdg_receive_packet(&rdg));
    assert(GetTickCount64() - start >= 100 && freerdp_get_last_error(ctx) == ERROR_TIMEOUT);
    puts("PASS silent gateway after HTTP negotiation");
    BIO_free(peer);
    BIO_free(out.bio);
    freerdp_context_free(rdp);
    freerdp_free(rdp);
    return 0;
}
