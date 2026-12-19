/* One process per RDP session. Only the private binary pipe carries credentials,
 * input and pixels. Build against FreeRDP 3.33+ and WinPR 3. */
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
#include <ctype.h>
#include <errno.h>

#ifdef _WIN32
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <winsock2.h>
#include <wincrypt.h>
#include <io.h>
#include <fcntl.h>
#else
#include <unistd.h>
#include <poll.h>
#include <signal.h>
#endif

#include <freerdp/freerdp.h>
#include <freerdp/error.h>
#include <freerdp/version.h>
#include <winpr/crt.h>
#include <winpr/string.h>
#include <winpr/synch.h>
#include <winpr/thread.h>
#include <winpr/ssl.h>
#if defined(__linux__) || defined(__APPLE__)
#include <winpr/winpr.h>
#endif
#include <freerdp/config.h>
#if defined(ITOP_RDP_DISP) && (!defined(WITH_CHANNELS) || !defined(CHANNEL_DISP_CLIENT) || !defined(CHANNEL_DRDYNVC_CLIENT))
#undef ITOP_RDP_DISP
#endif
#ifdef ITOP_RDP_DISP
#include <freerdp/client/channels.h>
#include <freerdp/client/cmdline.h>
#include <freerdp/client/disp.h>
#include <freerdp/channels/drdynvc.h>
#include <winpr/cast.h>
#endif

#if FREERDP_VERSION_MAJOR != 3 || FREERDP_VERSION_MINOR < 33
#error "FreeRDP 3.33 or later in the 3.x series is required for certificate validation"
#endif

enum { HOST, PORT, USER, PASS, PIN, GW_HOST, GW_PORT, GW_USER, GW_PASS, FIELD_COUNT };
enum { READY = 1, FRAME, UNCHANGED, CERTIFICATE, FAILURE, PATCH };
enum { BAD_OPTIONS = 1, CONNECT_FAILED, DISCONNECTED, BAD_SIZE, BAD_GATEWAY_CERT,
       PIN_MISMATCH, REDIRECT_DENIED, NETWORK_LOST, BAD_TARGET_CERT,
       TARGET_REVOKED, GATEWAY_REVOKED, TARGET_STATUS_UNKNOWN, GATEWAY_STATUS_UNKNOWN,
       TARGET_TIME_INVALID, GATEWAY_TIME_INVALID, TARGET_NAME_INVALID, GATEWAY_NAME_INVALID,
       DISPLAY_FAILED, GATEWAY_DENIED, GATEWAY_TIMEOUT, GATEWAY_UNAVAILABLE };
enum { MAX_BYTES = 65536, MAX_AXIS = 8192, MAX_PIXELS = 4000000 };

typedef struct {
    rdpContext base;
    BOOL dirty, verified, gateway_verified, use_gateway;
    BOOL extended, fullscreen_update;
    HANDLE login_done;
    UINT32 left, top, right, bottom;
#ifdef ITOP_RDP_DISP
    UINT32 next_width, next_height, next_count;
    DispClientContext *display;
    UINT32 max_monitors;
#endif
    char pin[65], untrusted[65];
    uint32_t error;
} Session;

static FILE *output;
#ifdef ITOP_RDP_DISP
/* One session per process. Keep the lock alive through channel teardown. */
static CRITICAL_SECTION display_lock;
#endif

/* Keep library output and diagnostics completely separate from the protocol. */
static BOOL setup_io(void)
{
#ifdef _WIN32
    int fd = _dup(_fileno(stdout));
    if (fd < 0 || _setmode(fd, _O_BINARY) < 0 || _setmode(_fileno(stdin), _O_BINARY) < 0)
        return FALSE;
    output = _fdopen(fd, "wb");
    if (!freopen("NUL", "w", stdout) || !freopen("NUL", "w", stderr))
        return FALSE;
#else
    signal(SIGPIPE, SIG_IGN);
    output = fdopen(dup(STDOUT_FILENO), "wb");
    if (!freopen("/dev/null", "w", stdout) || !freopen("/dev/null", "w", stderr))
        return FALSE;
#endif
    return output && setvbuf(stdin, NULL, _IONBF, 0) == 0;
}

static uint16_t le16(const BYTE *p)
{
    return (uint16_t)(p[0] | (p[1] << 8));
}

static BOOL header(uint32_t kind, uint32_t a, uint32_t b)
{
    const uint32_t values[] = {kind, a, b};
    BYTE bytes[12];
    for (size_t i = 0; i < sizeof(bytes); ++i)
        bytes[i] = (BYTE)(values[i / 4] >> (8 * (i % 4)));
    return fwrite(bytes, 1, sizeof(bytes), output) == sizeof(bytes);
}

static BOOL read_field(char *text, const BYTE *len)
{
    uint32_t n = le16(len) | ((uint32_t)le16(len + 2) << 16);
    if (n > MAX_BYTES || fread(text, 1, n, stdin) != n || memchr(text, 0, n))
        return FALSE;
    text[n] = 0;
    return !n || ConvertUtf8NToWChar(text, n, NULL, 0) > 0;
}

static BOOL set_address(rdpSettings *s, BOOL gateway, const char *host, const char *port)
{
    if (!*host || !*port || strlen(port) > 5 || strspn(port, "0123456789") != strlen(port))
        return FALSE;
    unsigned long number = strtoul(port, NULL, 10);
    return number && number <= UINT16_MAX &&
        freerdp_settings_set_string(s, gateway ? FreeRDP_GatewayHostname : FreeRDP_ServerHostname, host) &&
        freerdp_settings_set_uint32(s, gateway ? FreeRDP_GatewayPort : FreeRDP_ServerPort, (UINT32)number);
}

static BOOL credentials(rdpSettings *s, BOOL gateway, char *user, const char *pass)
{
    const char *domain = "";
    char *slash = strchr(user, '\\');
    if (slash) {
        *slash = 0;
        domain = user;
        user = slash + 1;
    }
    return *user && *pass &&
        freerdp_settings_set_string(s, gateway ? FreeRDP_GatewayDomain : FreeRDP_Domain, domain) &&
        freerdp_settings_set_string(s, gateway ? FreeRDP_GatewayUsername : FreeRDP_Username, user) &&
        freerdp_settings_set_string(s, gateway ? FreeRDP_GatewayPassword : FreeRDP_Password, pass);
}

static BOOL valid_layout(UINT32 width, UINT32 height, UINT32 count)
{
    return (count == 1 || count == 2) && width >= count * 320 && height >= 240 &&
           width <= MAX_AXIS && height <= MAX_AXIS && width * height <= MAX_PIXELS &&
           width % (2 * count) == 0;
}

#ifdef ITOP_RDP_DISP
/* Only the Display Control DVC is registered. In particular we never load
 * drive, sound or clipboard plugins, even if a global client profile has them. */
static BOOL display_channels(freerdp *rdp)
{
    rdpContext *ctx = rdp->context;
    PVIRTUALCHANNELENTRY entry = freerdp_channels_load_static_addin_entry(
        DRDYNVC_SVC_CHANNEL_NAME, NULL, NULL, FREERDP_ADDIN_CHANNEL_STATIC | FREERDP_ADDIN_CHANNEL_ENTRYEX);
    return entry && freerdp_channels_client_load_ex(ctx->channels, ctx->settings,
        WINPR_FUNC_PTR_CAST(entry, PVIRTUALCHANNELENTRYEX), ctx->settings) == 0;
}

static UINT display_caps(DispClientContext *display, UINT32 count, UINT32 a, UINT32 b)
{
    (void)a;
    (void)b;
    Session *session = display->custom;
    EnterCriticalSection(&display_lock);
    if (session->display == display)
        session->max_monitors = count;
    LeaveCriticalSection(&display_lock);
    return CHANNEL_RC_OK;
}

static void display_open(void *context, const ChannelConnectedEventArgs *event)
{
    if (strcmp(event->name, DISP_DVC_CHANNEL_NAME) || !event->pInterface)
        return;
    Session *session = context;
    EnterCriticalSection(&display_lock);
    session->display = event->pInterface;
    session->max_monitors = 0;
    session->display->custom = session;
    session->display->DisplayControlCaps = display_caps;
    LeaveCriticalSection(&display_lock);
}

static void display_close(void *context, const ChannelDisconnectedEventArgs *event)
{
    if (strcmp(event->name, DISP_DVC_CHANNEL_NAME))
        return;
    Session *session = context;
    EnterCriticalSection(&display_lock);
    session->display = NULL;
    session->max_monitors = 0;
    LeaveCriticalSection(&display_lock);
}
#endif

static BOOL layout(Session *session, UINT32 width, UINT32 height, UINT32 count, BOOL dynamic)
{
    if (!valid_layout(width, height, count))
        return FALSE;
    rdpSettings *settings = session->base.settings;
    if (!freerdp_settings_set_uint32(settings, FreeRDP_DesktopWidth, width) ||
        !freerdp_settings_set_uint32(settings, FreeRDP_DesktopHeight, height))
        return FALSE;
    if (count == 2) {
        INT32 half = (INT32)(width / 2);
        rdpMonitor monitors[] = {
            { .x = 0, .width = half, .height = (INT32)height, .is_primary = 1 },
            { .x = half, .width = half, .height = (INT32)height, .orig_screen = 1 }
        };
        if (!freerdp_settings_set_bool(settings, FreeRDP_UseMultimon, TRUE) ||
            !freerdp_settings_set_bool(settings, FreeRDP_SupportMonitorLayoutPdu, TRUE) ||
            !freerdp_settings_set_monitor_def_array_sorted(settings, monitors, 2))
            return FALSE;
    }
#ifdef ITOP_RDP_DISP
    if (dynamic && freerdp_channels_load_static_addin_entry(DISP_CHANNEL_NAME, NULL, NULL,
                                                            FREERDP_ADDIN_CHANNEL_DYNAMIC)) {
        const char *args[] = { DISP_CHANNEL_NAME };
        session->base.instance->LoadChannels = display_channels;
        return freerdp_register_addin_provider(freerdp_channels_load_static_addin_entry, 0) == CHANNEL_RC_OK &&
               freerdp_client_add_dynamic_channel(settings, 1, args) &&
               freerdp_settings_set_bool(settings, FreeRDP_SupportDynamicChannels, TRUE) &&
               freerdp_settings_set_bool(settings, FreeRDP_SupportDisplayControl, TRUE) &&
               PubSub_SubscribeChannelConnected(session->base.pubSub, display_open) >= 0 &&
               PubSub_SubscribeChannelDisconnected(session->base.pubSub, display_close) >= 0;
    }
#else
    (void)dynamic;
#endif
    return TRUE;
}

static void request_layout(Session *session, UINT32 width, UINT32 height, UINT32 count)
{
#ifdef ITOP_RDP_DISP
    if (!valid_layout(width, height, count))
        return;
    EnterCriticalSection(&display_lock);
    DispClientContext *display = session->display;
    if (!display || !session->max_monitors) {
        // The first window size may arrive before the display capabilities.
        session->next_width = width;
        session->next_height = height;
        session->next_count = count;
    } else if (count <= session->max_monitors && display->SendMonitorLayout) {
        session->next_count = 0;
        DISPLAY_CONTROL_MONITOR_LAYOUT areas[2] = {0};
        for (UINT32 i = 0; i < count; ++i) {
            areas[i].Flags = i == 0 ? DISPLAY_CONTROL_MONITOR_PRIMARY : 0;
            areas[i].Left = (INT32)(i * width / count);
            areas[i].Width = width / count;
            areas[i].Height = height;
            areas[i].PhysicalWidth = width / (4 * count);
            areas[i].PhysicalHeight = height / 4;
            areas[i].DesktopScaleFactor = areas[i].DeviceScaleFactor = 100;
        }
        UINT status = display->SendMonitorLayout(display, count, areas);
        if (status != CHANNEL_RC_OK)
            session->max_monitors = 0;
    }
    LeaveCriticalSection(&display_lock);
#else
    (void)session; (void)width; (void)height; (void)count;
#endif
}

static BOOL configure(Session *session, char fields[][MAX_BYTES + 1])
{
    rdpSettings *s = session->base.settings;
    BYTE len[4];
    UINT32 width = 1280, height = 720, monitors = 1, dynamic = 0;
    if (fread(len, 1, 4, stdin) != 4)
        return FALSE;
#ifdef _WIN32
    /* Even older clients get the same mandatory checks below. */
    if (memcmp(len, "CRL1", 4) == 0 && fread(len, 1, 4, stdin) != 4)
        return FALSE;
#endif
    if (memcmp(len, "RDP2", 4) == 0) {
        BYTE options[8];
        if (fread(options, 1, 8, stdin) != 8 || fread(len, 1, 4, stdin) != 4)
            return FALSE;
        session->extended = TRUE;
        width = le16(options);
        height = le16(options + 2);
        monitors = le16(options + 4);
        dynamic = le16(options + 6);
    }
    for (unsigned i = 0; i < FIELD_COUNT; ++i)
        if ((i && fread(len, 1, 4, stdin) != 4) || !read_field(fields[i], len))
            return FALSE;

    if (*fields[PIN]) {
        if (strlen(fields[PIN]) != 64)
            return FALSE;
        for (size_t i = 0; i < 64; ++i) {
            unsigned char c = (unsigned char)fields[PIN][i];
            if (!isxdigit(c))
                return FALSE;
            session->pin[i] = (char)tolower(c);
        }
    }

    session->use_gateway = *fields[GW_HOST] != 0;
    if (!session->use_gateway && (*fields[GW_USER] || *fields[GW_PASS] ||
        (*fields[GW_PORT] && strcmp(fields[GW_PORT], "0"))))
        return FALSE;
    if (session->use_gateway &&
        (!set_address(s, TRUE, fields[GW_HOST], fields[GW_PORT]) ||
         !credentials(s, TRUE, fields[GW_USER], fields[GW_PASS])))
        return FALSE;

    /* Only NLA. No local resource redirection or automatic
     * transport fallback to a direct connection when using the gateway. */
    const FreeRDP_Settings_Keys_Bool disabled[] = {
        FreeRDP_RdpSecurity, FreeRDP_TlsSecurity, FreeRDP_AadSecurity, FreeRDP_RdstlsSecurity,
        FreeRDP_IgnoreCertificate, FreeRDP_AutoAcceptCertificate, FreeRDP_AutoReconnectionEnabled,
        FreeRDP_GatewayUseSameCredentials, FreeRDP_GatewayBypassLocal, FreeRDP_GatewayUdpTransport,
        FreeRDP_RedirectClipboard, FreeRDP_RedirectDrives, FreeRDP_RedirectHomeDrive,
        FreeRDP_RedirectSmartCards, FreeRDP_RedirectPrinters, FreeRDP_DeviceRedirection,
        FreeRDP_AudioCapture, FreeRDP_AudioPlayback, FreeRDP_SupportGraphicsPipeline,
        FreeRDP_SupportDynamicChannels, FreeRDP_SupportMultitransport
    };
    for (size_t i = 0; i < sizeof(disabled) / sizeof(disabled[0]); ++i)
        if (!freerdp_settings_set_bool(s, disabled[i], FALSE))
            return FALSE;

    return set_address(s, FALSE, fields[HOST], fields[PORT]) &&
        credentials(s, FALSE, fields[USER], fields[PASS]) &&
        freerdp_set_gateway_usage_method(s, session->use_gateway ? TSC_PROXY_MODE_DIRECT : TSC_PROXY_MODE_NONE_DIRECT) &&
        freerdp_settings_get_bool(s, FreeRDP_GatewayEnabled) == session->use_gateway &&
        !freerdp_settings_get_bool(s, FreeRDP_GatewayBypassLocal) &&
        freerdp_settings_set_bool(s, FreeRDP_NlaSecurity, TRUE) &&
        freerdp_settings_set_bool(s, FreeRDP_ExtSecurity, TRUE) &&
        freerdp_settings_set_bool(s, FreeRDP_Authentication, TRUE) &&
        freerdp_settings_set_bool(s, FreeRDP_ExternalCertificateManagement, TRUE) &&
        freerdp_settings_set_string(s, FreeRDP_CertificateAcceptedFingerprints, NULL) &&
        freerdp_settings_set_uint32(s, FreeRDP_ClusterInfoFlags, 0) &&
        freerdp_settings_set_uint32(s, FreeRDP_TcpConnectTimeout, 10000) &&
        /* An RD Gateway may be waiting for human approval. Keep the short
         * TCP dial timeout independent of each gateway response timeout. */
        (!session->use_gateway || freerdp_settings_set_uint32(s, FreeRDP_GatewayResponseTimeout, 120000)) &&
        layout(session, width, height, monitors, dynamic != 0) &&
        freerdp_settings_set_uint32(s, FreeRDP_ColorDepth, 32) &&
        freerdp_settings_set_bool(s, FreeRDP_SoftwareGdi, TRUE);
}

static BOOL deny_redirect(freerdp *rdp)
{
    Session *session = (Session *)rdp->context;
    if (!session->error)
        session->error = REDIRECT_DENIED;
    return FALSE;
}

#ifdef _WIN32
/* FreeRDP supplies the leaf first, then any issuers sent by the peer.
 * The memory store helps chain building only. Trust roots come from Windows. */
static uint32_t windows_trust(const char *pem, const char *host, BOOL gateway)
{
    static const char end[] = "-----END CERTIFICATE-----";
    uint32_t error = gateway ? BAD_GATEWAY_CERT : BAD_TARGET_CERT;
    const uint32_t unknown = gateway ? GATEWAY_STATUS_UNKNOWN : TARGET_STATUS_UNKNOWN;
    HCERTSTORE store = CertOpenStore(CERT_STORE_PROV_MEMORY, 0, 0, CERT_STORE_CREATE_NEW_FLAG, NULL);
    PCCERT_CONTEXT leaf = NULL;
    PCCERT_CHAIN_CONTEXT chain = NULL;
    WCHAR *name = ConvertUtf8ToWCharAlloc(host, NULL);
    if (!store || !name)
        goto cleanup;

    while ((pem = strstr(pem, "-----BEGIN CERTIFICATE-----")) != NULL) {
        const char *next = strstr(pem, end);
        if (!next)
            goto cleanup;
        next += sizeof(end) - 1;
        DWORD length = (DWORD)(next - pem), bytes = length;
        BYTE *der = malloc(bytes);
        BOOL added = der &&
            CryptStringToBinaryA(pem, length, CRYPT_STRING_BASE64HEADER, der, &bytes, NULL, NULL) &&
            CertAddEncodedCertificateToStore(store, X509_ASN_ENCODING, der, bytes,
                                               CERT_STORE_ADD_USE_EXISTING, leaf ? NULL : &leaf);
        free(der);
        if (!added)
            goto cleanup;
        pem = next;
    }

    LPSTR usage = szOID_PKIX_KP_SERVER_AUTH;
    CERT_CHAIN_PARA params = {0};
    params.cbSize = sizeof(params);
    params.RequestedUsage.dwType = USAGE_MATCH_TYPE_AND;
    params.RequestedUsage.Usage.cUsageIdentifier = 1;
    params.RequestedUsage.Usage.rgpszUsageIdentifier = &usage;
    /* URL retrieval and revocation retrieval have separate cache-only flags.
     * Do not contact arbitrary URLs supplied by a peer before authentication. */
    DWORD flags = CERT_CHAIN_CACHE_ONLY_URL_RETRIEVAL | CERT_CHAIN_DISABLE_AUTH_ROOT_AUTO_UPDATE |
                  CERT_CHAIN_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT | CERT_CHAIN_REVOCATION_CHECK_CACHE_ONLY;
    if (!leaf || !CertGetCertificateChain(NULL, leaf, NULL, store, &params, flags, NULL, &chain))
        goto cleanup;
    DWORD status = chain->TrustStatus.dwErrorStatus;
    if (status & CERT_TRUST_IS_REVOKED) {
        error = gateway ? GATEWAY_REVOKED : TARGET_REVOKED;
        goto cleanup;
    }
    if (status & CERT_TRUST_IS_NOT_TIME_VALID) {
        error = gateway ? GATEWAY_TIME_INVALID : TARGET_TIME_INVALID;
        goto cleanup;
    }
    const DWORD unavailable = CERT_TRUST_REVOCATION_STATUS_UNKNOWN | CERT_TRUST_IS_OFFLINE_REVOCATION;
    if (status & ~unavailable)
        goto cleanup;
    /* A directly trusted leaf would itself be excluded as the root. */
    if ((status & unavailable) || !chain->cChain || chain->rgpChain[0]->cElement < 2) {
        error = unknown;
        goto cleanup;
    }
    PCERT_SIMPLE_CHAIN path = chain->rgpChain[0];
    for (DWORD i = 0; i + 1 < path->cElement; ++i) {
        PCERT_REVOCATION_INFO info = path->rgpElement[i]->pRevocationInfo;
        if (!info || info->dwRevocationResult != ERROR_SUCCESS) {
            error = unknown;
            goto cleanup;
        }
    }

    SSL_EXTRA_CERT_CHAIN_POLICY_PARA ssl = {0};
    ssl.cbSize = sizeof(ssl);
    ssl.dwAuthType = AUTHTYPE_SERVER;
    ssl.pwszServerName = name;
    CERT_CHAIN_POLICY_PARA policy = {0};
    policy.cbSize = sizeof(policy);
    policy.pvExtraPolicyPara = &ssl;
    CERT_CHAIN_POLICY_STATUS result = {0};
    result.cbSize = sizeof(result);
    if (CertVerifyCertificateChainPolicy(CERT_CHAIN_POLICY_SSL, chain, &policy, &result)) {
        if (result.dwError == 0)
            error = 0;
        else if (result.dwError == (DWORD)CERT_E_CN_NO_MATCH)
            error = gateway ? GATEWAY_NAME_INVALID : TARGET_NAME_INVALID;
    }
cleanup:
    if (chain)
        CertFreeCertificateChain(chain);
    if (leaf)
        CertFreeCertificateContext(leaf);
    if (store)
        CertCloseStore(store, 0);
    free(name);
    return error;
}
#endif

/* ExternalCertificateManagement invokes us even for trusted certificates.
 * Never consult the client's known-hosts database or persist an exception. */
static int verify(freerdp *rdp, const BYTE *pem, size_t size, const char *host, UINT16 port, DWORD flags)
{
    Session *session = (Session *)rdp->context;
    const rdpSettings *s = rdp->context->settings;
    BOOL gateway = (flags & VERIFY_CERT_FLAG_GATEWAY) != 0;
    const char *expected = freerdp_settings_get_string(s, gateway ? FreeRDP_GatewayHostname : FreeRDP_ServerHostname);
    UINT32 expected_port = freerdp_settings_get_uint32(s, gateway ? FreeRDP_GatewayPort : FreeRDP_ServerPort);
    if ((flags & VERIFY_CERT_FLAG_REDIRECT) || !host || !expected || strcmp(host, expected) ||
        port != expected_port || (gateway && !session->use_gateway))
        return deny_redirect(rdp);
    BOOL *verified = gateway ? &session->gateway_verified : &session->verified;
    *verified = FALSE;
    if (session->error)
        return 0;
    session->error = gateway ? BAD_GATEWAY_CERT : BAD_TARGET_CERT;
    if (!size || !pem || size > 16 * 1024 * 1024)
        return 0;

    char *copy = malloc(size + 1);
    if (!copy)
        return 0;
    memcpy(copy, pem, size);
    copy[size] = 0;
    rdpCertificate *cert = freerdp_certificate_new_from_pem(copy);
    if (!cert) {
        free(copy);
        return 0;
    }

    BOOL name_ok = freerdp_certificate_matches_hostname(cert, expected, strlen(expected));
    BOOL pinned = !gateway && session->pin[0];
#ifdef _WIN32
    session->error = windows_trust(copy, expected, gateway);
    if (!session->error && !name_ok)
        session->error = gateway ? GATEWAY_NAME_INVALID : TARGET_NAME_INVALID;
    /* A saved fingerprint can only narrow an otherwise valid Windows chain. */
    BOOL check_hash = !session->error && pinned;
#else
    if (!pinned && name_ok && freerdp_certificate_verify(cert, NULL))
        session->error = 0;
    BOOL check_hash = !gateway && session->error;
#endif
    free(copy);
    if (check_hash) {
        session->error = PIN_MISMATCH;
        char *hash = freerdp_certificate_get_fingerprint_by_hash_ex(cert, "sha256", FALSE);
        if (hash && strlen(hash) == 64) {
            for (size_t i = 0; i < 64; ++i)
                hash[i] = (char)tolower((unsigned char)hash[i]);
            if (pinned)
                session->error = strcmp(hash, session->pin) == 0 ? 0 : PIN_MISMATCH;
#ifndef _WIN32
            else {
                memcpy(session->untrusted, hash, 65);
                session->error = CONNECT_FAILED;
            }
#endif
        }
        free(hash);
    }
    freerdp_certificate_free(cert);
    *verified = session->error == 0;
    return *verified ? 2 : 0;
}

static BOOL valid_size(rdpContext *context)
{
    UINT32 w = freerdp_settings_get_uint32(context->settings, FreeRDP_DesktopWidth);
    UINT32 h = freerdp_settings_get_uint32(context->settings, FreeRDP_DesktopHeight);
    if (!w || !h || w > MAX_AXIS || h > MAX_AXIS || (uint64_t)w * h > MAX_PIXELS) {
        ((Session *)context)->error = BAD_SIZE;
        return FALSE;
    }
    return TRUE;
}

static BOOL resize(rdpContext *context)
{
    ((Session *)context)->fullscreen_update = TRUE;
    return valid_size(context) && gdi_resize(context->gdi,
        freerdp_settings_get_uint32(context->settings, FreeRDP_DesktopWidth),
        freerdp_settings_get_uint32(context->settings, FreeRDP_DesktopHeight));
}

static BOOL begin_paint(rdpContext *context)
{
    HGDI_WND window = context->gdi->primary->hdc->hwnd;
    window->invalid->null = TRUE;
    window->ninvalid = 0;
    return TRUE;
}

static BOOL end_paint(rdpContext *context)
{
    Session *s = (Session *)context;
    HGDI_RGN r = context->gdi->primary->hdc->hwnd->invalid;
    if (!r->null && r->w > 0 && r->h > 0) {
        if (r->x < 0 || r->y < 0 || r->x > context->gdi->width - r->w ||
            r->y > context->gdi->height - r->h) {
            s->fullscreen_update = TRUE;
            return TRUE;
        }
        UINT32 x = (UINT32)r->x, y = (UINT32)r->y;
        UINT32 right = x + (UINT32)r->w, bottom = y + (UINT32)r->h;
        if (!s->dirty || x < s->left) s->left = x;
        if (!s->dirty || y < s->top) s->top = y;
        if (!s->dirty || right > s->right) s->right = right;
        if (!s->dirty || bottom > s->bottom) s->bottom = bottom;
        s->dirty = TRUE;
    }
    return TRUE;
}

static BOOL connected(freerdp *rdp)
{
    rdpContext *context = rdp->context;
    Session *session = (Session *)context;
    if (!session->verified || !freerdp_settings_get_bool(context->settings, FreeRDP_NlaSecurity) ||
        (session->use_gateway && !session->gateway_verified) ||
        !valid_size(context) || !gdi_init(rdp, PIXEL_FORMAT_RGBA32))
        return FALSE;
    context->update->BeginPaint = begin_paint;
    context->update->EndPaint = end_paint;
    context->update->DesktopResize = resize;
    session->fullscreen_update = TRUE;
    return TRUE;
}

static BOOL frame(Session *session)
{
    rdpGdi *gdi = session->base.gdi;
    if (!session->dirty && !session->fullscreen_update)
        return header(UNCHANGED, 0, 0);
    if (!gdi || !gdi->primary_buffer || gdi->width <= 0 || gdi->height <= 0 ||
        gdi->width > MAX_AXIS || gdi->height > MAX_AXIS ||
        (uint64_t)gdi->width * gdi->height > MAX_PIXELS || gdi->stride < (UINT32)gdi->width * 4)
        return header(FAILURE, BAD_SIZE, 0);
    UINT32 x0 = 0, y0 = 0, w = (UINT32)gdi->width, h = (UINT32)gdi->height;
    if (session->extended && !session->fullscreen_update &&
        session->right <= w && session->bottom <= h &&
        (session->left || session->top || session->right != w || session->bottom != h)) {
        x0 = session->left;
        y0 = session->top;
        w = session->right - x0;
        h = session->bottom - y0;
        if (!header(PATCH, x0 | (y0 << 16), w | (h << 16)))
            return FALSE;
    } else if (!header(FRAME, w, h))
        return FALSE;
    size_t bytes = (size_t)w * 4;
    for (UINT32 y = y0; y < y0 + h; ++y) {
        BYTE *row = gdi->primary_buffer + (size_t)y * gdi->stride + x0 * 4;
        for (size_t x = 3; x < bytes; x += 4)
            row[x] = 255;
        if (fwrite(row, 1, bytes, output) != bytes)
            return FALSE;
    }
    session->dirty = session->fullscreen_update = FALSE;
    return TRUE;
}

static BOOL input(rdpInput *device, const BYTE *cmd)
{
    UINT16 flags = le16(cmd + 2), x = le16(cmd + 4), y = le16(cmd + 6);
    switch (le16(cmd)) {
    case 1: return freerdp_input_send_mouse_event(device, flags, x, y);
    case 2: return x <= 255 && freerdp_input_send_keyboard_event(device, flags, (UINT8)x);
    case 3: return freerdp_input_send_unicode_keyboard_event(device, flags, x);
    default: return FALSE;
    }
}

static int command_pending(void)
{
#ifdef _WIN32
    DWORD available = 0;
    if (!PeekNamedPipe(GetStdHandle(STD_INPUT_HANDLE), NULL, 0, NULL, &available, NULL))
        return -1;
    return available ? 1 : 0;
#else
    struct pollfd fd = {STDIN_FILENO, POLLIN, 0};
    int status;
    do {
        status = poll(&fd, 1, 0);
    } while (status < 0 && errno == EINTR);
    return status;
#endif
}

/* No commands precede READY. While freerdp_connect owns the calling
 * thread, observe the parent closing its end of stdin without consuming
 * any bytes. Only the connecting thread may tear down the transport. */
static DWORD WINAPI watch_login(LPVOID arg)
{
    Session *session = arg;
    while (WaitForSingleObject(session->login_done, 25) == WAIT_TIMEOUT) {
        if (command_pending() != 0) {
            freerdp_abort_connect_context(&session->base);
            break;
        }
    }
    return 0;
}

static BOOL connect_session(Session *session)
{
    session->login_done = CreateEvent(NULL, TRUE, FALSE, NULL);
    if (!session->login_done)
        return FALSE;
    HANDLE watcher = CreateThread(NULL, 0, watch_login, session, 0, NULL);
    BOOL active = FALSE;
    if (watcher) {
        active = freerdp_connect(session->base.instance);
        SetEvent(session->login_done);
        WaitForSingleObject(watcher, INFINITE);
        CloseHandle(watcher);
    }
    CloseHandle(session->login_done);
    session->login_done = NULL;
    return active;
}

static uint32_t connection_error(Session *session, uint32_t fallback)
{
    if (session->error)
        return session->error;
    rdpContext *context = &session->base;
    UINT32 last = freerdp_get_last_error(context);
    if (freerdp_error_info(context->instance) == ERRINFO_CLOSE_STACK_ON_DRIVER_FAILURE ||
        last == FREERDP_ERROR_CLOSE_STACK_ON_DRIVER_FAILURE)
        return DISPLAY_FAILED;
    if (session->use_gateway && session->gateway_verified && !session->verified) {
        if (last == ERROR_TIMEOUT)
            return GATEWAY_TIMEOUT;
        if (last == FREERDP_ERROR_CONNECT_ACCESS_DENIED || last == (UINT32)E_ACCESSDENIED ||
            last == 0x800759DAu || last == 0x800759DBu) /* RDG RAP / NAP */
            return GATEWAY_DENIED;
        return GATEWAY_UNAVAILABLE;
    }
    return fallback;
}

/* Pump FreeRDP independently of the frontend's frame rate. Only a frame
 * request elicits a post-connect response, including a terminal error. */
static void run(Session *session)
{
    rdpContext *context = &session->base;
    for (;;) {
        int pending = command_pending();
        if (pending < 0)
            return;
        if (!session->error) {
            HANDLE events[64];
            DWORD count = freerdp_get_event_handles(context, events, 64);
            DWORD status = count ? WaitForMultipleObjects(count, events, FALSE, pending ? 0 : 10) : WAIT_FAILED;
            if (status == WAIT_FAILED || (status != WAIT_TIMEOUT && !freerdp_check_event_handles(context)) ||
                freerdp_shall_disconnect_context(context)) {
                session->error = connection_error(session,
                    freerdp_get_last_error(context) == FREERDP_ERROR_CONNECT_TRANSPORT_FAILED
                        ? NETWORK_LOST : DISCONNECTED);
            }
        }
        if (!pending && !session->error)
            continue;
        BYTE command[8];
        if (fread(command, 1, sizeof(command), stdin) != sizeof(command) || le16(command) == 4)
            return;
        if (le16(command) == 0) {
            if (session->error) {
                header(FAILURE, session->error, 0);
                return;
            }
#ifdef ITOP_RDP_DISP
            if (session->next_count)
                request_layout(session, session->next_width, session->next_height, session->next_count);
#endif
            if (session->extended && le16(command + 2) == 1)
                session->fullscreen_update = TRUE;
            if (!frame(session) || fflush(output))
                return;
        } else if (le16(command) == 5 && session->extended) {
            if (!session->error)
                request_layout(session, le16(command + 4), le16(command + 6), le16(command + 2));
        } else if (!session->error && !input(context->input, command)) {
            session->error = DISCONNECTED;
        }
    }
}

/* Clear both the live settings and FreeRDP's reconnect backup. */
static BOOL clear_passwords(rdpContext *context)
{
    const FreeRDP_Settings_Keys_String keys[] = { FreeRDP_Password, FreeRDP_GatewayPassword };
    for (size_t i = 0; i < sizeof(keys) / sizeof(keys[0]); ++i) {
        char *password = freerdp_settings_get_string_writable(context->settings, keys[i]);
        if (password)
            SecureZeroMemory(password, strlen(password));
        if (!freerdp_settings_set_string(context->settings, keys[i], NULL))
            return FALSE;
    }
    return freerdp_persist_credentials(context);
}

int main(int argc, char **argv)
{
#if defined(__linux__) || defined(__APPLE__)
    int major, minor, patch;
    freerdp_get_version(&major, &minor, &patch);
    if (major != 3 || minor < 33)
        return 1;
    winpr_get_version(&major, &minor, &patch);
    if (major != 3 || minor < 33)
        return 1;
    if (argc == 2 && strcmp(argv[1], "--check-runtime") == 0)
        return 0;
#endif
    (void)argv;
    if (argc != 1 || !setup_io())
        return 1;
#ifdef _WIN32
    WSADATA data;
    if (WSAStartup(MAKEWORD(2, 2), &data))
        return 1;
#endif
    if (!winpr_InitializeSSL(WINPR_SSL_INIT_DEFAULT))
        return 1;
    freerdp *rdp = freerdp_new();
    if (!rdp)
        return 1;
    rdp->ContextSize = sizeof(Session);
    rdp->VerifyX509Certificate = verify;
    rdp->Redirect = deny_redirect;
    rdp->PostConnect = connected;
    rdp->PostDisconnect = gdi_free;
    if (!freerdp_context_new(rdp)) {
        freerdp_free(rdp);
        return 1;
    }
    Session *session = (Session *)rdp->context;
#ifdef ITOP_RDP_DISP
    InitializeCriticalSection(&display_lock);
#endif
    static char fields[FIELD_COUNT][MAX_BYTES + 1];
    BOOL valid = configure(session, fields);
    SecureZeroMemory(fields, sizeof(fields));
    BOOL active = valid && connect_session(session);
    BOOL cleared = clear_passwords(rdp->context);
    if (!valid)
        header(FAILURE, BAD_OPTIONS, 0);
    else if (!active && session->untrusted[0]) {
        if (header(CERTIFICATE, 0, 0))
            fwrite(session->untrusted, 1, 64, output);
    } else if (!active || !cleared || !rdp->context->gdi || session->error)
        header(FAILURE, connection_error(session, CONNECT_FAILED), 0);
    else if (header(READY, rdp->context->gdi->width, rdp->context->gdi->height) && fflush(output) == 0)
        run(session);
    fflush(output);
    int result = EXIT_SUCCESS;
    if (active) {
        /* FreeRDP 3 sends the user-requested MCS Disconnect Provider Ultimatum
         * only for a locally cancelled connection. Notify the target through
         * the still-open gateway before releasing either TLS transport. */
        if (!session->error && !freerdp_abort_connect_context(rdp->context))
            result = EXIT_FAILURE;
        if (!freerdp_disconnect(rdp))
            result = EXIT_FAILURE;
    }
    freerdp_context_free(rdp);
#ifdef ITOP_RDP_DISP
    DeleteCriticalSection(&display_lock);
#endif
    freerdp_free(rdp);
    fclose(output);
#ifdef _WIN32
    WSACleanup();
#endif
    return result;
}
