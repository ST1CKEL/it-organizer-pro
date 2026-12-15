using System.Net;
using System.Net.Http.Headers;
using System.Text.Json;

namespace Organizer.Team;

/// <summary>One selected service. Tokens are supplied per operation and are never put in URLs.</summary>
public sealed class TeamClient : IDisposable
{
    const int MaxResponse = 56_000_000;
    readonly HttpClient http;
    public Uri Address { get; }

    public TeamClient(string address)
    {
        Address = ValidateAddress(address);
        // Normal platform certificate verification; never follow redirects with an access token.
        http = new HttpClient(new SocketsHttpHandler { AllowAutoRedirect = false, UseCookies = false, UseProxy = false })
        {
            BaseAddress = Address,
            Timeout = TimeSpan.FromSeconds(20),
        };
    }

    public static Uri ValidateAddress(string address)
    {
        if (!Uri.TryCreate(address, UriKind.Absolute, out var uri)
            || uri.Scheme is not ("http" or "https") || !string.IsNullOrEmpty(uri.UserInfo)
            || !string.IsNullOrEmpty(uri.Query) || !string.IsNullOrEmpty(uri.Fragment) || uri.AbsolutePath != "/"
            || uri.Scheme == "http" && !(IPAddress.TryParse(uri.Host.Trim('[', ']'), out var ip) && IPAddress.IsLoopback(ip)))
            throw new ArgumentException("Dienstadresse erfordert HTTPS; HTTP ist nur für eine Loopback-IP erlaubt.");
        return uri;
    }

    public Task<TeamState> Create(CreateTeam request, string bootstrap, CancellationToken cancel = default) =>
        Send<TeamState>(HttpMethod.Post, "v1/teams", bootstrap, request, null, cancel);
    public async Task<TeamHead> Head(Guid id, string token, CancellationToken cancel = default)
    {
        var head = await Send<TeamHead>(HttpMethod.Get, $"v1/teams/{id:D}/head", token, null, null, cancel);
        if (head.Id != id || head.Members is null || head.Invitations is null)
            throw new TeamFailure(502, "INVALID_RESPONSE", "Ungültige Arbeitsbereichsübersicht.");
        return head;
    }
    public async Task<TeamState> Get(Guid id, string token, CancellationToken cancel = default)
    {
        var state = await Send<TeamState>(HttpMethod.Get, $"v1/teams/{id:D}", token, null, null, cancel);
        if (state.Id != id || state.Revision < 1 || state.Ciphertext is null || state.Members is null || state.Invitations is null)
            throw new TeamFailure(502, "INVALID_RESPONSE", "Dienst hat einen ungültigen Arbeitsbereich geliefert.");
        return state;
    }
    public async Task<TeamHistory> History(Guid id, string token, CancellationToken cancel = default)
    {
        var value = await Send<TeamHistory>(HttpMethod.Get, $"v1/teams/{id:D}/history", token, null, null, cancel);
        if (value.Id != id || value.Entries is not { Length: >= 1 and <= 13 }
            || value.Entries.Any(e => e is null || e.Revision < 1 || e.Member is not { Length: <= 128 } || e.Member.Any(char.IsControl))
            || value.Revision != value.Entries[0].Revision
            || value.Entries.Zip(value.Entries.Skip(1)).Any(pair => pair.First.Revision <= pair.Second.Revision))
            throw new TeamFailure(502, "INVALID_RESPONSE", "Ungültiger Änderungsverlauf.");
        return value;
    }
    public async Task<TeamArchive> Archive(Guid id, string token, long revision, CancellationToken cancel = default)
    {
        var value = await Send<TeamArchive>(HttpMethod.Get, $"v1/teams/{id:D}/history/{revision}", token, null, null, cancel);
        if (value.Id != id || value.Revision != revision || value.Ciphertext is not { Length: > 0 and <= 41_000_000 })
            throw new TeamFailure(502, "INVALID_RESPONSE", "Ungültiger Archivstand.");
        return value;
    }
    public Task<CommitReceipt> Write(Guid id, string token, long revision, WriteTeam request, CancellationToken cancel = default) =>
        Send<CommitReceipt>(HttpMethod.Put, $"v1/teams/{id:D}", token, request, revision, cancel);
    public Task<CommitReceipt> Invite(Guid id, string token, long revision, InviteMember request, CancellationToken cancel = default) =>
        Send<CommitReceipt>(HttpMethod.Post, $"v1/teams/{id:D}/invitations", token, request, revision, cancel);
    public Task<CommitReceipt> Accept(Guid id, Guid invitation, string token, AcceptInvitation request, CancellationToken cancel = default) =>
        Send<CommitReceipt>(HttpMethod.Post, $"v1/teams/{id:D}/invitations/{invitation:D}/accept", token, request, null, cancel);
    public Task<CommitReceipt> Revoke(Guid id, Guid member, string token, long revision, MembershipChange request, CancellationToken cancel = default) =>
        Send<CommitReceipt>(HttpMethod.Post, $"v1/teams/{id:D}/members/{member:D}/revoke", token, request, revision, cancel);
    public Task<CommitReceipt> CancelInvitation(Guid id, Guid invitation, string token, long revision, MembershipChange request, CancellationToken cancel = default) =>
        Send<CommitReceipt>(HttpMethod.Post, $"v1/teams/{id:D}/invitations/{invitation:D}/cancel", token, request, revision, cancel);

    async Task<T> Send<T>(HttpMethod method, string path, string token, object? body, long? revision, CancellationToken cancel)
    {
        using var timeout = CancellationTokenSource.CreateLinkedTokenSource(cancel);
        timeout.CancelAfter(TimeSpan.FromSeconds(20));
        cancel = timeout.Token;
        if (token.Length != 64 || !token.All(Uri.IsHexDigit)) throw new ArgumentException("Ungültiger Zugriffsschlüssel.");
        using var request = new HttpRequestMessage(method, path);
        request.Headers.Authorization = new AuthenticationHeaderValue("Bearer", token);
        if (revision is not null) request.Headers.IfMatch.Add(new EntityTagHeaderValue($"\"{revision}\""));
        if (body is not null)
        {
            var bytes = JsonSerializer.SerializeToUtf8Bytes(body, TeamJson.Options);
            request.Content = new ByteArrayContent(bytes);
            request.Content.Headers.ContentType = new("application/json");
        }
        using var response = await http.SendAsync(request, HttpCompletionOption.ResponseHeadersRead, cancel);
        if (response.Content.Headers.ContentLength > MaxResponse)
            throw new TeamFailure(502, "INVALID_RESPONSE", "Dienstantwort ist zu groß.");
        using var buffer = new MemoryStream();
        await using (var stream = await response.Content.ReadAsStreamAsync(cancel))
        {
            var chunk = new byte[65536];
            int read;
            while ((read = await stream.ReadAsync(chunk, cancel)) > 0)
            {
                if (buffer.Length + read > MaxResponse) throw new TeamFailure(502, "INVALID_RESPONSE", "Dienstantwort ist zu groß.");
                buffer.Write(chunk, 0, read);
            }
        }
        if (!response.IsSuccessStatusCode)
        {
            // Only expose recognized protocol codes; never pass arbitrary remote text into the app/logs.
            var error = Read<TeamError>(buffer);
            var code = error?.Code;
            var message = code switch
            {
                "REVISION_CONFLICT" => "Der Arbeitsbereich wurde geändert. Entwurf behalten und Änderungen vergleichen.",
                "ROLE_REQUIRED" => "Deine Rolle erlaubt diese Änderung nicht.",
                "ACCESS_DENIED" => "Zugang fehlt oder wurde entzogen.",
                "INVITATION_EXPIRED" => "Die Einladung ist abgelaufen.",
                "INVITATION_USED" => "Die Einladung wurde bereits verwendet.",
                "INVITATION_INVALID" => "Die Einladung ist ungültig oder für einen anderen Empfänger bestimmt.",
                "LAST_ADMIN" => "Die letzte Administration kann nicht entfernt werden.",
                "NOT_FOUND" => "Der gemeinsame Arbeitsbereich wurde nicht gefunden.",
                "BUSY" => "Der Teamdienst ist ausgelastet. Später erneut versuchen.",
                "REVISION_UNAVAILABLE" => "Diese Revision ist nicht verfügbar.",
                "INVALID_REQUEST" or "INVALID_REVISION" or "REVISION_REQUIRED" => "Die Anfrage wurde abgewiesen.",
                _ => "Der Teamdienst konnte die Anfrage nicht ausführen.",
            };
            var known = code is not null && message != "Der Teamdienst konnte die Anfrage nicht ausführen.";
            // The service logs failures under a random identifier; accept only that exact shape.
            if (!known && response.Headers.TryGetValues("X-Error-Id", out var ids) && ids.SingleOrDefault() is { Length: 8 } errorId
                && errorId.All(c => char.IsAsciiHexDigitLower(c) || char.IsAsciiDigit(c)))
                message += " Fehler-ID: " + errorId;
            throw new TeamFailure((int)response.StatusCode, known ? code! : "SERVICE_ERROR", message);
        }
        var value = Read<T>(buffer) ?? throw new TeamFailure(502, "INVALID_RESPONSE", "Dienstantwort ist ungültig.");
        var receivedRevision = value switch { TeamState state => state.Revision, TeamHead head => head.Revision,
            TeamHistory history => history.Revision, TeamArchive archive => archive.Revision, CommitReceipt receipt => receipt.Revision, _ => 0 };
        if (receivedRevision < 1 || response.Headers.ETag is not { IsWeak: false } etag || etag.Tag != $"\"{receivedRevision}\"")
            throw new TeamFailure(502, "INVALID_RESPONSE", "Die Versionsbestätigung des Dienstes ist ungültig.");
        return value;
    }
    static T? Read<T>(MemoryStream buffer)
    {
        try { return JsonSerializer.Deserialize<T>(buffer.GetBuffer().AsSpan(0, (int)buffer.Length), TeamJson.Options); }
        catch (JsonException) { return default; }
    }
    public void Dispose() => http.Dispose();
}
