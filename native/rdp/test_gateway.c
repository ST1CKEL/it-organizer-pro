/* Unit tests for our FreeRDP 3.34.2 patch. Compile only with test_gateway.sh.
 * All traffic stays inside memory BIOs, including the TLS handshake. */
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

static void check_peer_close(rdpContext *ctx)
{
    BIO *peer = NULL;
    rdpTls out = { .context = ctx };
    assert(BIO_new_bio_pair(&out.bio, 0, &peer, 0));
    rdpRdg rdg = { .context = ctx, .tlsOut = &out, .httpReady = TRUE,
                   .state = RDG_CLIENT_STATE_HANDSHAKE };
    rdg.transferEncoding.isWebsocketTransport = TRUE;
    websocket_context *ws = websocket_context_new();
    assert(ws);
    rdg.transferEncoding.websocket = ws;
    /* A server-initiated Close is answered once. The last data and a preceding
     * empty Ping must not be confused with it. Leave both wire directions open. */
    const BYTE frames[] = { 0x89, 0, 0x82, 2, 0x88, 0, 0x88, 0 };
    assert(BIO_write(peer, frames, sizeof(frames)) == sizeof(frames));
    BYTE buf[32];
    assert(websocket_context_read(ws, out.bio, buf, sizeof(buf)) == 2);
    assert(buf[0] == 0x88 && buf[1] == 0);
    assert(websocket_context_read(ws, out.bio, buf, sizeof(buf)) == 0);
    assert(!BIO_should_retry(out.bio));
    rdg_disconnect_channel(&rdg);
    assert(BIO_ctrl_pending(peer) == 12 && BIO_read(peer, buf, sizeof(buf)) == 12);
    assert(buf[0] == 0x8a && buf[1] == 0x80 && buf[6] == 0x88 && buf[7] == 0x80);
    websocket_context_free(ws);
    BIO_free(peer);
    BIO_free(out.bio);
}

static void handshake_step(SSL *tls)
{
    int rc = SSL_do_handshake(tls);
    if (rc != 1) {
        int error = SSL_get_error(tls, rc);
        assert(error == SSL_ERROR_WANT_READ || error == SSL_ERROR_WANT_WRITE);
    }
}

/* Use real TLS records so a WebSocket Close and a TLS alert cannot be confused.
 * The server can close its TLS write side first, or answer our WebSocket Close
 * while keeping TLS open. No socket timing or relay behavior is assumed. */
static void check_tls_close(rdpContext *ctx, const char *cert, const char *key, BOOL peer_first)
{
    SSL_CTX *config = SSL_CTX_new(TLS_method());
    assert(config && SSL_CTX_set_min_proto_version(config, TLS1_3_VERSION));
    assert(SSL_CTX_set_max_proto_version(config, TLS1_3_VERSION));
    assert(SSL_CTX_set_ciphersuites(config, "TLS_AES_128_GCM_SHA256"));
    assert(SSL_CTX_load_verify_locations(config, cert, NULL));
    SSL *client = SSL_new(config), *server = SSL_new(config);
    assert(client && server && SSL_use_certificate_file(server, cert, SSL_FILETYPE_PEM));
    assert(SSL_use_PrivateKey_file(server, key, SSL_FILETYPE_PEM));
    assert(SSL_set_num_tickets(server, 0));
    SSL_set_verify(client, SSL_VERIFY_PEER, NULL);
    assert(SSL_set1_host(client, "rdgw.test"));
    SSL_set_connect_state(client);
    SSL_set_accept_state(server);
    BIO *left = NULL, *right = NULL;
    assert(BIO_new_bio_pair(&left, 0, &right, 0));
    SSL_set_bio(client, left, left);
    SSL_set_bio(server, right, right);
    for (int i = 0; i < 10 && !(SSL_is_init_finished(client) && SSL_is_init_finished(server)); ++i) {
        handshake_step(client);
        handshake_step(server);
    }
    assert(SSL_is_init_finished(client) && SSL_is_init_finished(server));
    assert(SSL_get_verify_result(client) == X509_V_OK && BIO_ctrl_pending(right) == 0);

    rdpTls out = { .context = ctx, .ssl = client, .bio = BIO_new(BIO_f_ssl()) };
    assert(out.bio && BIO_set_ssl(out.bio, client, BIO_NOCLOSE));
    rdpRdg rdg = { .context = ctx, .tlsOut = &out, .httpReady = TRUE,
                   .state = RDG_CLIENT_STATE_HANDSHAKE };
    InitializeCriticalSection(&rdg.writeSection);
    rdg.transferEncoding.isWebsocketTransport = TRUE;
    rdg.transferEncoding.websocket = websocket_context_new();
    assert(rdg.transferEncoding.websocket);
    BYTE buf[32];
    UINT32 error = peer_first ? ERROR_TIMEOUT : FREERDP_ERROR_CONNECT_ACCESS_DENIED;
    freerdp_set_last_error(ctx, error);
    if (peer_first) {
        assert(SSL_shutdown(server) == 0);
        assert(BIO_read(out.bio, buf, sizeof(buf)) == 0);
        assert(SSL_get_shutdown(client) & SSL_RECEIVED_SHUTDOWN);
        rdg_disconnect_channel(&rdg);
        rdg.state = RDG_CLIENT_STATE_OPENED;
        rdg_disconnect_channel(&rdg);
        assert(BIO_ctrl_pending(right) == 0);

        /* Classic HTTP uses two TLS connections. Only the request writer's
         * shutdown can suppress its terminating chunk. */
        BIO *peer = NULL;
        rdpTls other = { .context = ctx };
        assert(BIO_new_bio_pair(&other.bio, 0, &peer, 0));
        rdg.transferEncoding.isWebsocketTransport = FALSE;
        rdg.state = RDG_CLIENT_STATE_HANDSHAKE;
        rdg.tlsIn = &other;
        rdg_disconnect_channel(&rdg);
        assert(BIO_read(peer, buf, sizeof(buf)) == 5 && !memcmp(buf, "0\r\n\r\n", 5));
        rdg.tlsIn = &out;
        rdg.tlsOut = &other;
        rdg_disconnect_channel(&rdg);
        assert(BIO_ctrl_pending(right) == 0 && BIO_ctrl_pending(peer) == 0);
        BIO_free(other.bio);
        BIO_free(peer);
    } else {
        /* A late ping and binary payload containing 88 00 are not a Close.
         * Split the real Close across TLS records and leave the pipe open. */
        const BYTE response[] = { 0x89, 1, 42, 0x82, 2, 0x88, 0, 0x88, 2, 3, 232 };
        assert(SSL_write(server, response, sizeof(response) - 1) == sizeof(response) - 1);
        assert(SSL_write(server, response + sizeof(response) - 1, 1) == 1);
        rdg_disconnect_channel(&rdg);
        assert(!BIO_should_retry(out.bio) && !SSL_pending(client) && !BIO_ctrl_pending(left));
        assert(BIO_ctrl_pending(right) == 30); /* 8-byte masked Close + 22 bytes TLS */
        assert(SSL_read(server, buf, sizeof(buf)) == 8);
        assert(buf[0] == 0x88 && buf[1] == 0x82);
        assert((buf[6] ^ buf[2]) == 3 && (buf[7] ^ buf[3]) == 232);
    }
    assert(freerdp_get_last_error(ctx) == error && BIO_ctrl_pending(right) == 0);
    /* FreeRDP's TLS BIO destructor calls SSL_shutdown after rdg_disconnect_channel. */
    assert(SSL_shutdown(client) == (peer_first ? 1 : 0));
    assert(BIO_ctrl_pending(right) == 24);
    int rc = SSL_read(server, buf, sizeof(buf));
    assert(rc == 0 && SSL_get_error(server, rc) == SSL_ERROR_ZERO_RETURN);
    assert(BIO_ctrl_pending(right) == 0 && (SSL_get_shutdown(server) & SSL_RECEIVED_SHUTDOWN));
    assert(SSL_shutdown(server) == 1 && SSL_shutdown(client) == 1);
    assert(BIO_ctrl_pending(right) == 0);
    websocket_context_free(rdg.transferEncoding.websocket);
    DeleteCriticalSection(&rdg.writeSection);
    BIO_free_all(out.bio);
    SSL_free(client);
    SSL_free(server);
    SSL_CTX_free(config);
}

int main(int argc, char **argv)
{
    assert(argc == 3);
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
    check_peer_close(ctx);
    puts("PASS one empty Pong and one Close on peer-initiated WebSocket shutdown");
    check_tls_close(ctx, argv[1], argv[2], FALSE);
    check_tls_close(ctx, argv[1], argv[2], TRUE);
    puts("PASS TLS 1.3: one WebSocket Close before TLS shutdown, none after, 24-byte close_notify");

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
