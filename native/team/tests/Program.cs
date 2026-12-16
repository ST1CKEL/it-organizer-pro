using System.Diagnostics;
using System.Net;
using System.Security.Cryptography;
using System.Security.Cryptography.X509Certificates;
using System.Text;
using System.Text.Json;
using Microsoft.AspNetCore.Builder;
using Microsoft.AspNetCore.Hosting;
using Microsoft.AspNetCore.Hosting.Server;
using Microsoft.AspNetCore.Hosting.Server.Features;
using Microsoft.AspNetCore.Http;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.Extensions.Logging;
using Organizer.Team;

if (args.Length == 2 && args[0] == "--lock-probe")
{
    try { using var duplicate = new TeamStore(args[1]); Environment.Exit(2); }
    catch (IOException) { Environment.Exit(0); }
    return;
}
if (args.Contains("--tls-probe"))
{
    var probe = JsonSerializer.Deserialize<Probe>(await Console.In.ReadToEndAsync(), TeamJson.Options)!;
    using var client = new TeamClient(probe.Address);
    try { await client.Get(probe.Id, probe.Token); Environment.Exit(probe.Trusted ? 0 : 2); }
    catch (HttpRequestException) { Environment.Exit(probe.Trusted ? 3 : 0); }
    return;
}

var helper = args.Length > 0 ? Path.GetFullPath(args[0]) : throw new Exception("Pfad zum gebauten itop-team-crypto erforderlich.");
// The service TLS probes below require OpenSSL's per-process trust settings.
// The native client's workspace and sharing tests are portable.
if (args is [_, "--native-only"])
{
    await NativeTeamTests.Run(helper);
    ComparisonViewTests.Run();
    return;
}
var root = Path.Combine(Path.GetTempPath(), "itop-team-test-" + Guid.NewGuid().ToString("N"));
Directory.CreateDirectory(root);
int passed = 0;
void Check(bool condition, string name)
{
    if (!condition) throw new Exception("FAILED: " + name);
    Console.WriteLine("PASS " + name); passed++;
}
async Task Error(Func<Task> action, int status, string code, string name)
{
    try { await action(); throw new Exception("FAILED (accepted): " + name); }
    catch (TeamFailure exception) { Check(exception.Status == status && exception.Code == code, name); }
}
var clock = new TestClock(DateTimeOffset.UtcNow);
WebApplication? app = null;
var crypto = new AgeCrypto(helper);
try
{
    foreach (var address in new[] { "http://example.com", "http://localhost", "http://0.0.0.0:8080", "https://user:secret@example.com", "https://example.com/?token=secret", "https://example.com/path", "file:///tmp/socket" })
    {
        try { TeamClient.ValidateAddress(address); throw new Exception("Unsafe URL accepted"); }
        catch (ArgumentException) { }
    }
    Check(TeamClient.ValidateAddress("http://[::1]:8080").IsLoopback, "client rejects insecure remote URLs and accepts literal IPv6 loopback");
    foreach (var url in new[] { "http://0.0.0.0:0", "http://localhost:0", "http://127.0.0.1:0;http://*:8080" })
    {
        try { var invalid = TeamServer.Build(["--urls", url, "--data-dir", Path.Combine(root, "unused")]); await invalid.DisposeAsync(); throw new Exception("Unsafe binding accepted"); }
        catch (InvalidOperationException exception) when (exception.Message.Contains("HTTPS")) { }
    }
    Check(!Directory.Exists(Path.Combine(root, "unused")), "service rejects insecure bindings before opening storage");
    var storeDirectory = Path.Combine(root, "data");
    var (pfx, authority) = Certificates(root);
    app = TeamServer.Build(["--urls", "http://127.0.0.1:0;https://127.0.0.1:0", "--data-dir", storeDirectory,
        "--Kestrel:Certificates:Default:Path", pfx, "--Logging:LogLevel:Default", "None"], clock);
    await app.StartAsync();
    var addresses = app.Services.GetRequiredService<IServer>().Features.Get<IServerAddressesFeature>()!.Addresses;
    var httpAddress = addresses.Single(a => a.StartsWith("http:"));
    var tlsAddress = addresses.Single(a => a.StartsWith("https:"));
    using var ownerClient = new TeamClient(httpAddress);
    using var secondClient = new TeamClient(httpAddress);
    using var raw = new HttpClient { BaseAddress = new Uri(httpAddress) };
    var bootstrap = File.ReadAllText(Path.Combine(storeDirectory, "bootstrap.token"));
    var owner = await crypto.Identity(); var reader = await crypto.Identity(); var editor = await crypto.Identity();
    Check(!owner.ToString().Contains(owner.Identity), "identity formatting omits its private key");
    var admin2 = await crypto.Identity(); var invited = await crypto.Identity();
    var ownerToken = TeamStore.NewToken(); var readerToken = TeamStore.NewToken(); var editorToken = TeamStore.NewToken(); var admin2Token = TeamStore.NewToken();
    var ownerId = Guid.NewGuid(); var readerId = Guid.NewGuid(); var editorId = Guid.NewGuid(); var admin2Id = Guid.NewGuid();
    var team = Guid.NewGuid();
    var secret = Encoding.UTF8.GetBytes("Shared secret \ud83d\udd11; never on service disk or metadata");
    var cipher = await crypto.Encrypt([owner.Recipient], secret);
    var create = new CreateTeam(team, "Testbestand", ownerId, "Administration", owner.Recipient, TeamStore.HashToken(ownerToken), cipher);
    await Error(async () => { await ownerClient.Create(create, TeamStore.NewToken()); }, 401, "ACCESS_DENIED", "bootstrap credential required");
    var initial = await ownerClient.Create(create, bootstrap);
    Check(initial.Revision == 1 && initial.Members.Single().Role == TeamRole.Admin, "create encrypted workspace with first administrator");
    Check((await ownerClient.Create(create, bootstrap)).Revision == 1, "creation retry is idempotent");
    await Error(async () => { await secondClient.Get(team, TeamStore.HashToken(ownerToken)); }, 401, "ACCESS_DENIED", "a stored token hash cannot authenticate");
    await Raw(HttpMethod.Get, $"v1/teams/{team}", null, null, null, 401, "ACCESS_DENIED");
    Check(await RejectedBeforeBody($"/v1/teams/{team}", TeamStore.NewToken()), "unknown token is rejected before a large request body is read");
    Check(await RejectedBeforeBody("/v1/teams", TeamStore.NewToken()), "wrong bootstrap token is rejected before a large request body is read");
    var fetched = await secondClient.Get(team, ownerToken);
    Check((await crypto.Decrypt(owner.Identity, fetched.Ciphertext)).SequenceEqual(secret), "second HTTP client reads owner-encrypted data");
    var stateJson = JsonSerializer.Serialize(fetched, TeamJson.Options);
    Check(!stateJson.Contains("token", StringComparison.OrdinalIgnoreCase) && !stateJson.Contains(owner.Identity)
        && !stateJson.Contains(TeamStore.HashToken(ownerToken)), "normal responses omit access credentials and hashes");
    await Raw(HttpMethod.Put, $"v1/teams/{team}", ownerToken, new WriteTeam(Guid.NewGuid(), cipher), null, 428, "REVISION_REQUIRED");
    foreach (var tag in new[] { "*", "W/\"1\"", "1", "\"+1\"", "\"1\", \"2\"", "\"0\"", "\"01\"" })
        await Raw(HttpMethod.Put, $"v1/teams/{team}", ownerToken, new WriteTeam(Guid.NewGuid(), cipher), tag, 400, "INVALID_REVISION");
    await RawJson("{\"operationId\":\"" + Guid.NewGuid() + "\",\"ciphertext\":null}", 400);
    await RawJson("{\"operationId\":\"" + Guid.NewGuid() + "\",\"ciphertext\":\"!\",\"unknown\":\"secret\"}", 400);
    await Raw(HttpMethod.Post, $"v1/teams/{team}/invitations", ownerToken,
        new { operationId = Guid.NewGuid(), invitationId = Guid.NewGuid(), name = "x", role = 2, recipient = reader.Recipient,
            tokenHash = TeamStore.HashToken(TeamStore.NewToken()), expiresAt = clock.Now + 300, ciphertext = cipher }, "\"1\"", 400, "INVALID_REQUEST");

    var readerInviteToken = TeamStore.NewToken(); var readerInviteId = Guid.NewGuid();
    cipher = await crypto.Encrypt([owner.Recipient, reader.Recipient], secret);
    await Error(async () => { await ownerClient.Invite(team, ownerToken, 1, new(Guid.NewGuid(), Guid.NewGuid(), "Invalid expiry", TeamRole.Reader,
        reader.Recipient, TeamStore.HashToken(readerInviteToken), clock.Now + 59, cipher)); }, 400, "INVALID_REQUEST", "invitation lifetime lower bound enforced");
    await Error(async () => { await ownerClient.Invite(team, ownerToken, 1, new(Guid.NewGuid(), Guid.NewGuid(), "Invalid expiry", TeamRole.Reader,
        reader.Recipient, TeamStore.HashToken(readerInviteToken), clock.Now + 604801, cipher)); }, 400, "INVALID_REQUEST", "invitation lifetime upper bound enforced");
    await ownerClient.Invite(team, ownerToken, 1, new(Guid.NewGuid(), readerInviteId, "Lesen", TeamRole.Reader,
        reader.Recipient, TeamStore.HashToken(readerInviteToken), clock.Now + 300, cipher));
    await Error(async () => { await secondClient.Get(team, readerInviteToken); }, 401, "ACCESS_DENIED", "invitation token is not a member token");
    await Error(async () => { await secondClient.Accept(team, readerInviteId, readerInviteToken,
        new(readerId, TeamStore.HashToken(readerToken), editor.Recipient)); }, 401, "INVITATION_INVALID", "invitation bound to recipient");
    var acceptReader = new AcceptInvitation(readerId, TeamStore.HashToken(readerToken), reader.Recipient);
    await Raw(HttpMethod.Post, $"v1/teams/{team}/invitations/{readerInviteId}/accept", readerInviteToken,
        new { memberId = readerId, tokenHash = TeamStore.HashToken(readerToken), recipient = reader.Recipient, role = "admin" }, null, 400, "INVALID_REQUEST");
    Check((await secondClient.Accept(team, readerInviteId, readerInviteToken, acceptReader)).Revision == 3, "reader accepts invitation");
    Check((await secondClient.Accept(team, readerInviteId, readerInviteToken, acceptReader)).AlreadyApplied, "lost invitation response can be retried without duplicate member");
    await Error(async () => { await secondClient.Accept(team, readerInviteId, readerInviteToken,
        new(Guid.NewGuid(), TeamStore.HashToken(readerToken), reader.Recipient)); }, 410, "INVITATION_USED", "invitation cannot create a second member");
    fetched = await secondClient.Get(team, readerToken);
    Check((await crypto.Decrypt(reader.Identity, fetched.Ciphertext)).SequenceEqual(secret) && fetched.Members.Single(m => m.Id == readerId).Role == TeamRole.Reader,
        "reader can decrypt the entire shared vault and receives only assigned role");
    var disk = Path.Combine(storeDirectory, "team-" + team.ToString("N") + ".json");
    var before = SHA256.HashData(File.ReadAllBytes(disk));
    await Error(async () => { await secondClient.Write(team, readerToken, 3, new(Guid.NewGuid(), cipher)); }, 403, "ROLE_REQUIRED", "reader write denied on server");
    await Error(async () => { await secondClient.Invite(team, readerToken, 3, new(Guid.NewGuid(), Guid.NewGuid(), "x", TeamRole.Admin,
        invited.Recipient, TeamStore.HashToken(TeamStore.NewToken()), clock.Now + 300, cipher)); }, 403, "ROLE_REQUIRED", "reader cannot invite administrators");
    Check(SHA256.HashData(File.ReadAllBytes(disk)).SequenceEqual(before), "rejected role operations leave disk unchanged");
    await Error(async () => { await ownerClient.Revoke(team, ownerId, ownerToken, 3, new(Guid.NewGuid(), cipher)); }, 409, "LAST_ADMIN", "last administrator protected");

    var editorInvitation = Guid.NewGuid(); var editorInvitationToken = TeamStore.NewToken();
    cipher = await crypto.Encrypt([owner.Recipient, reader.Recipient, editor.Recipient], secret);
    await ownerClient.Invite(team, ownerToken, 3, new(Guid.NewGuid(), editorInvitation, "Bearbeitung", TeamRole.Editor,
        editor.Recipient, TeamStore.HashToken(editorInvitationToken), clock.Now + 300, cipher));
    await secondClient.Accept(team, editorInvitation, editorInvitationToken, new(editorId, TeamStore.HashToken(editorToken), editor.Recipient));
    await Error(async () => { await secondClient.Revoke(team, readerId, editorToken, 5, new(Guid.NewGuid(), cipher)); }, 403, "ROLE_REQUIRED", "editor cannot revoke members");
    var draftA = await crypto.Encrypt([owner.Recipient, reader.Recipient, editor.Recipient], "Draft A"u8.ToArray());
    var draftB = await crypto.Encrypt([owner.Recipient, reader.Recipient, editor.Recipient], "Draft B"u8.ToArray());
    var writeA = new WriteTeam(Guid.NewGuid(), draftA); var writeB = new WriteTeam(Guid.NewGuid(), draftB);
    async Task<bool> TryWrite(TeamClient client, string token, WriteTeam write)
    {
        try { await client.Write(team, token, 5, write); return true; }
        catch (TeamFailure exception) when (exception.Status == 412) { return false; }
    }
    var winners = await Task.WhenAll(TryWrite(ownerClient, ownerToken, writeA), TryWrite(secondClient, editorToken, writeB));
    Check(winners.Count(w => w) == 1, "concurrent clients: exactly one commit succeeds, one conflicts");
    var winner = winners[0] ? writeA : writeB; var winnerToken = winners[0] ? ownerToken : editorToken;
    var committed = await secondClient.Get(team, ownerToken);
    Check(committed.Revision == 6 && committed.Ciphertext.SequenceEqual(winner.Ciphertext), "conflict preserves committed ciphertext");
    Check((await ownerClient.Write(team, winnerToken, 5, winner)).AlreadyApplied, "lost write response can be retried against original revision");
    await Error(async () => { await ownerClient.Write(team, winnerToken, 5, winner with { Ciphertext = cipher }); }, 400, "INVALID_REQUEST", "operation identifier cannot be reused for another draft");
    await Error(async () => { await secondClient.Write(team, editorToken, 5, new(Guid.NewGuid(), draftB)); }, 412, "REVISION_CONFLICT", "stale client cannot silently overwrite data");

    var adminInvitation = Guid.NewGuid(); var adminInvitationToken = TeamStore.NewToken();
    cipher = await crypto.Encrypt([owner.Recipient, reader.Recipient, editor.Recipient, admin2.Recipient], secret);
    await ownerClient.Invite(team, ownerToken, 6, new(Guid.NewGuid(), adminInvitation, "Zweite Administration", TeamRole.Admin,
        admin2.Recipient, TeamStore.HashToken(adminInvitationToken), clock.Now + 300, cipher));
    await secondClient.Accept(team, adminInvitation, adminInvitationToken, new(admin2Id, TeamStore.HashToken(admin2Token), admin2.Recipient));
    cipher = await crypto.Encrypt([owner.Recipient, reader.Recipient, admin2.Recipient], "Secret after revocation"u8.ToArray());
    await secondClient.Revoke(team, editorId, admin2Token, 8, new(Guid.NewGuid(), cipher));
    await Error(async () => { await secondClient.Get(team, editorToken); }, 401, "ACCESS_DENIED", "revoked member cannot download current state");
    try { await crypto.Decrypt(editor.Identity, cipher); throw new Exception("Revoked identity decrypted new state"); }
    catch (InvalidOperationException exception) when (exception.Message.Contains("Verschlüsselung fehlgeschlagen")) { }
    Check((await crypto.Decrypt(reader.Identity, cipher)).SequenceEqual("Secret after revocation"u8.ToArray()), "new ciphertext excludes revoked identity and remains readable by active member");
    cipher = await crypto.Encrypt([owner.Recipient, reader.Recipient], secret);
    await ownerClient.Revoke(team, admin2Id, ownerToken, 9, new(Guid.NewGuid(), cipher));
    var cancelledId = Guid.NewGuid(); var cancelledToken = TeamStore.NewToken();
    await ownerClient.Invite(team, ownerToken, 10, new(Guid.NewGuid(), cancelledId, "Abgebrochen", TeamRole.Editor,
        invited.Recipient, TeamStore.HashToken(cancelledToken), clock.Now + 300, await crypto.Encrypt([owner.Recipient, reader.Recipient, invited.Recipient], secret)));
    await ownerClient.CancelInvitation(team, cancelledId, ownerToken, 11, new(Guid.NewGuid(), cipher));
    await Error(async () => { await secondClient.Accept(team, cancelledId, cancelledToken,
        new(Guid.NewGuid(), TeamStore.HashToken(TeamStore.NewToken()), invited.Recipient)); }, 401, "INVITATION_INVALID", "cancelled invitation rejected");
    var expiredId = Guid.NewGuid(); var expiredToken = TeamStore.NewToken();
    await ownerClient.Invite(team, ownerToken, 12, new(Guid.NewGuid(), expiredId, "Abgelaufen", TeamRole.Reader,
        invited.Recipient, TeamStore.HashToken(expiredToken), clock.Now + 60, await crypto.Encrypt([owner.Recipient, reader.Recipient, invited.Recipient], secret)));
    clock.Advance(61);
    await Error(async () => { await secondClient.Accept(team, expiredId, expiredToken,
        new(Guid.NewGuid(), TeamStore.HashToken(TeamStore.NewToken()), invited.Recipient)); }, 410, "INVITATION_EXPIRED", "expired invitation rejected using service clock");
    Check((await ownerClient.Get(team, ownerToken)).Invitations.Length == 0, "expired and consumed invitations absent from normal state");
    await ownerClient.Write(team, ownerToken, 13, new(Guid.NewGuid(), cipher));
    Check(File.Exists(disk + ".previous"), "previous encrypted revision preserved");
    Check(Directory.GetFiles(storeDirectory).Where(p => Path.GetFileName(p) is not ("bootstrap.token" or "service.lock")).All(p =>
    {
        var text = File.ReadAllText(p);
        return !text.Contains(Encoding.UTF8.GetString(secret)) && !text.Contains(ownerToken) && !text.Contains(readerToken)
            && !text.Contains(owner.Identity) && !text.Contains(reader.Identity);
    }), "service files contain no plaintext vault, member tokens or private identities");
    if (!OperatingSystem.IsWindows())
        Check(File.GetUnixFileMode(disk) == (UnixFileMode.UserRead | UnixFileMode.UserWrite)
            && File.GetUnixFileMode(storeDirectory) == (UnixFileMode.UserRead | UnixFileMode.UserWrite | UnixFileMode.UserExecute), "service storage is private to its OS user");
    try { using var duplicate = new TeamStore(storeDirectory); throw new Exception("Duplicate store opened"); }
    catch (IOException) { Check(true, "second store cannot open live data directory"); }
    var lockProbe = Child(); lockProbe.ArgumentList.Add("--lock-probe"); lockProbe.ArgumentList.Add(storeDirectory);
    using (var child = Process.Start(lockProbe)!)
    {
        child.StandardInput.Close();
        using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(10));
        try { await child.WaitForExitAsync(timeout.Token); }
        finally { if (!child.HasExited) child.Kill(true); }
        Check(child.ExitCode == 0, "separate OS process cannot open live data directory");
    }

    await TlsProbe(tlsAddress, team, ownerToken, authority, trusted: true);
    await TlsProbe(tlsAddress, team, ownerToken, authority, trusted: false);
    var undamaged = File.ReadAllBytes(disk);
    File.WriteAllText(disk, "{bad-json");
    await Raw(HttpMethod.Get, $"v1/teams/{team}", ownerToken, null, null, 500, "SERVICE_ERROR");
    using (var failed = await raw.SendAsync(new HttpRequestMessage(HttpMethod.Get, $"v1/teams/{team}") { Headers = { Authorization = new("Bearer", ownerToken) } }))
    {
        var errorId = failed.Headers.TryGetValues(TeamServer.ErrorIdHeader, out var ids) ? ids.Single() : "";
        var body = await failed.Content.ReadAsStringAsync();
        Check(errorId.Length == 8 && errorId.All(Uri.IsHexDigit) && body.Contains(errorId) && !body.Contains("bad-json"),
            "service failure returns a correlatable error identifier without echoing internals");
    }
    try { await ownerClient.Get(team, ownerToken); throw new Exception("Corrupt state accepted"); }
    catch (TeamFailure exception) { Check(exception.Code == "SERVICE_ERROR" && exception.Message.Contains("Fehler-ID: "), "client shows the service error identifier"); }
    File.WriteAllBytes(disk, undamaged);
    if (!OperatingSystem.IsWindows())
    {
        var previous = File.ReadAllBytes(disk + ".previous");
        File.Delete(disk + ".previous");
        var sentinel = Path.Combine(root, "must-not-change"); File.WriteAllText(sentinel, "unchanged");
        File.CreateSymbolicLink(disk + ".previous", sentinel);
        await Raw(HttpMethod.Put, $"v1/teams/{team}", ownerToken, new WriteTeam(Guid.NewGuid(), cipher), "\"14\"", 500, "SERVICE_ERROR");
        Check(File.ReadAllBytes(disk).SequenceEqual(undamaged) && File.ReadAllText(sentinel) == "unchanged", "failed backup replacement preserves current state and symlink target");
        File.Delete(disk + ".previous"); File.WriteAllBytes(disk + ".previous", previous);
    }
    await app.StopAsync(); await app.DisposeAsync(); app = null;
    using (var reopened = new TeamStore(storeDirectory, clock))
    {
        var persisted = reopened.Get(team, readerToken);
        Check(persisted.Revision == 14 && (await crypto.Decrypt(reader.Identity, persisted.Ciphertext)).SequenceEqual(secret), "restart preserves members, version and decryptable ciphertext");
        var valid = File.ReadAllBytes(disk);
        File.WriteAllText(disk, "{corrupt");
        try { reopened.Get(team, ownerToken); throw new Exception("Corrupt state accepted"); }
        catch (IOException) { Check(true, "corrupt primary is rejected without silently replacing it"); }
        File.WriteAllBytes(disk, valid);
    }
    if (!OperatingSystem.IsWindows())
    {
        var link = Path.Combine(root, "link"); Directory.CreateSymbolicLink(link, storeDirectory);
        try { using var unsafeStore = new TeamStore(link); throw new Exception("Symlink store accepted"); }
        catch (IOException) { Check(true, "symlink storage directory rejected"); }
    }
    using (var cancelled = new CancellationTokenSource())
    {
        cancelled.Cancel();
        try { await crypto.Identity(cancelled.Token); throw new Exception("Cancelled crypto accepted"); }
        catch (OperationCanceledException) { Check(true, "cancelled crypto operation does not start a helper"); }
    }
    if (OperatingSystem.IsLinux())
    {
        var marker = Path.Combine(root, "helper.pid");
        var sleeper = Path.Combine(root, "sleep-helper");
        File.WriteAllText(sleeper, $"#!/bin/sh\nprintf '%s' \"$$\" > '{marker}'\nexec sleep 30\n");
        File.SetUnixFileMode(sleeper, UnixFileMode.UserRead | UnixFileMode.UserWrite | UnixFileMode.UserExecute);
        using var cancellation = new CancellationTokenSource(TimeSpan.FromMilliseconds(300));
        var watch = Stopwatch.StartNew();
        try { await new AgeCrypto(sleeper).Identity(cancellation.Token); throw new Exception("Running helper not cancelled"); }
        catch (OperationCanceledException)
        {
            Check(watch.Elapsed < TimeSpan.FromSeconds(3) && File.Exists(marker)
                && !Directory.Exists("/proc/" + File.ReadAllText(marker)), "cancelling running crypto kills and reaps the helper promptly");
        }
    }
    await TransportChecks(Check);
    Console.WriteLine($"Team integration: {passed} checks passed; real HTTP/TLS and age helper.");
    await NativeTeamTests.Run(helper);
    ComparisonViewTests.Run();

    async Task Raw(HttpMethod method, string path, string? token, object? body, string? etag, int expected, string code)
    {
        using var request = new HttpRequestMessage(method, path);
        if (token is not null) request.Headers.Authorization = new("Bearer", token);
        if (etag is not null) request.Headers.TryAddWithoutValidation("If-Match", etag);
        if (body is not null) request.Content = new StringContent(JsonSerializer.Serialize(body, TeamJson.Options), Encoding.UTF8, "application/json");
        using var response = await raw.SendAsync(request);
        var error = JsonSerializer.Deserialize<TeamError>(await response.Content.ReadAsByteArrayAsync(), TeamJson.Options);
        Check((int)response.StatusCode == expected && error?.Code == code && response.Headers.CacheControl?.NoStore == true,
            $"HTTP {expected} {code} ({etag ?? "no tag"})");
    }
    // Announces a 50 MB body but sends none of it: the response must arrive anyway.
    async Task<bool> RejectedBeforeBody(string path, string token)
    {
        var address = new Uri(httpAddress);
        using var socket = new System.Net.Sockets.TcpClient();
        await socket.ConnectAsync(address.Host, address.Port);
        var stream = socket.GetStream();
        await stream.WriteAsync(Encoding.ASCII.GetBytes($"PUT {path} HTTP/1.1\r\nHost: {address.Authority}\r\nAuthorization: Bearer {token}\r\n"
            + "If-Match: \"1\"\r\nContent-Type: application/json\r\nContent-Length: 50000000\r\n\r\n"));
        using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(5));
        var buffer = new byte[256];
        var read = await stream.ReadAsync(buffer, timeout.Token);
        return Encoding.ASCII.GetString(buffer, 0, read).StartsWith("HTTP/1.1 401", StringComparison.Ordinal);
    }
    async Task RawJson(string json, int expected)
    {
        using var request = new HttpRequestMessage(HttpMethod.Put, $"v1/teams/{team}");
        request.Headers.Authorization = new("Bearer", ownerToken);
        request.Headers.TryAddWithoutValidation("If-Match", "\"1\"");
        request.Content = new StringContent(json, Encoding.UTF8, "application/json");
        using var response = await raw.SendAsync(request);
        Check((int)response.StatusCode == expected && !(await response.Content.ReadAsStringAsync()).Contains("secret"), "malformed payload rejected with sanitized error");
    }
    async Task TlsProbe(string address, Guid id, string token, string rootCertificate, bool trusted)
    {
        var start = Child();
        start.ArgumentList.Add("--tls-probe");
        var emptyTrust = Path.Combine(root, trusted ? "trust" : "no-trust"); Directory.CreateDirectory(emptyTrust);
        start.Environment["SSL_CERT_DIR"] = emptyTrust;
        var trustFile = trusted ? rootCertificate : Path.Combine(emptyTrust, "empty.pem");
        if (!trusted) File.WriteAllText(trustFile, "");
        start.Environment["SSL_CERT_FILE"] = trustFile;
        using var process = Process.Start(start)!;
        await process.StandardInput.WriteAsync(JsonSerializer.Serialize(new Probe(address, id, token, trusted), TeamJson.Options));
        process.StandardInput.Close();
        var output = process.StandardOutput.ReadToEndAsync(); var error = process.StandardError.ReadToEndAsync();
        using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(30));
        try { await process.WaitForExitAsync(timeout.Token); }
        finally { if (!process.HasExited) process.Kill(true); }
        await Task.WhenAll(output, error);
        Check(process.ExitCode == 0 && !(await output).Contains(token) && !(await error).Contains(token),
            trusted ? "real TLS succeeds using OS trust configuration" : "real TLS rejects an untrusted certificate without bypass");
    }
}
finally
{
    if (app is not null) { await app.StopAsync(); await app.DisposeAsync(); }
    Directory.Delete(root, true);
}

static ProcessStartInfo Child()
{
    var start = new ProcessStartInfo(Environment.ProcessPath!) { UseShellExecute = false, RedirectStandardInput = true, RedirectStandardOutput = true, RedirectStandardError = true };
    if (Path.GetFileNameWithoutExtension(Environment.ProcessPath) == "dotnet") start.ArgumentList.Add(typeof(Probe).Assembly.Location);
    return start;
}

static async Task TransportChecks(Action<bool, string> check)
{
    var redirect = Guid.NewGuid(); var oversized = Guid.NewGuid(); var weak = Guid.NewGuid(); var failure = Guid.NewGuid(); var slow = Guid.NewGuid();
    var token = TeamStore.NewToken(); int redirects = 0;
    var streaming = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
    var builder = WebApplication.CreateBuilder(); builder.WebHost.UseUrls("http://127.0.0.1:0"); builder.Logging.ClearProviders();
    await using var app = builder.Build();
    app.MapGet("/unexpected", () => { Interlocked.Increment(ref redirects); return "unexpected"; });
    app.MapGet("/v1/teams/{id:guid}", async (Guid id, HttpContext context) =>
    {
        if (id == redirect) { context.Response.StatusCode = 302; context.Response.Headers.Location = "/unexpected"; return; }
        if (id == weak)
        {
            context.Response.Headers.ETag = "W/\"1\"";
            await context.Response.WriteAsJsonAsync(new TeamState(id, "Fixture", 1, [], [], [], 1), TeamJson.Options); return;
        }
        if (id == failure)
        {
            context.Response.StatusCode = 400;
            await context.Response.WriteAsJsonAsync(new TeamError(token, "remote secret " + token), TeamJson.Options); return;
        }
        if (id == oversized) context.Response.ContentLength = 56_000_001;
        else { context.Response.ContentType = "application/json"; await context.Response.WriteAsync("{"); }
        await context.Response.Body.FlushAsync();
        if (id == slow) streaming.TrySetResult();
        try { await Task.Delay(TimeSpan.FromSeconds(30), context.RequestAborted); }
        catch (OperationCanceledException) when (context.RequestAborted.IsCancellationRequested) { }
    });
    await app.StartAsync();
    var url = app.Services.GetRequiredService<IServer>().Features.Get<IServerAddressesFeature>()!.Addresses.Single();
    using var client = new TeamClient(url);
    try
    {
        try { await client.Get(redirect, token); throw new Exception("Redirect followed"); }
        catch (TeamFailure exception) { check(exception.Status == 302 && redirects == 0, "client never follows service redirects"); }
        try { await client.Get(oversized, token); throw new Exception("Oversized response accepted"); }
        catch (TeamFailure exception) { check(exception.Code == "INVALID_RESPONSE", "client rejects oversized response before buffering its body"); }
        try { await client.Get(weak, token); throw new Exception("Weak ETag accepted"); }
        catch (TeamFailure exception) { check(exception.Code == "INVALID_RESPONSE", "client rejects weak revision acknowledgement"); }
        try { await client.Get(failure, token); throw new Exception("Remote failure accepted"); }
        catch (TeamFailure exception) { check(exception.Code == "SERVICE_ERROR" && !exception.Message.Contains(token), "client does not reflect arbitrary remote error text or codes"); }
        using var cancel = new CancellationTokenSource();
        var reading = client.Get(slow, token, cancel.Token);
        await streaming.Task.WaitAsync(TimeSpan.FromSeconds(3));
        var watch = Stopwatch.StartNew(); cancel.Cancel();
        try { await reading; throw new Exception("Stalled body accepted"); }
        catch (OperationCanceledException) { check(watch.Elapsed < TimeSpan.FromSeconds(2), "client cancels a stalled response body after headers have arrived"); }
    }
    finally { await app.StopAsync(); }
}

static (string Pfx, string Authority) Certificates(string directory)
{
    using var rootKey = RSA.Create(2048);
    var rootRequest = new CertificateRequest("CN=ITOP test authority", rootKey, HashAlgorithmName.SHA256, RSASignaturePadding.Pkcs1);
    rootRequest.CertificateExtensions.Add(new X509BasicConstraintsExtension(true, false, 0, true));
    rootRequest.CertificateExtensions.Add(new X509KeyUsageExtension(X509KeyUsageFlags.KeyCertSign, true));
    using var authority = rootRequest.CreateSelfSigned(DateTimeOffset.UtcNow.AddDays(-1), DateTimeOffset.UtcNow.AddDays(2));
    using var key = RSA.Create(2048);
    var request = new CertificateRequest("CN=127.0.0.1", key, HashAlgorithmName.SHA256, RSASignaturePadding.Pkcs1);
    request.CertificateExtensions.Add(new X509BasicConstraintsExtension(false, false, 0, true));
    request.CertificateExtensions.Add(new X509EnhancedKeyUsageExtension(new OidCollection { new("1.3.6.1.5.5.7.3.1") }, true));
    var names = new SubjectAlternativeNameBuilder(); names.AddIpAddress(IPAddress.Loopback); request.CertificateExtensions.Add(names.Build());
    using var publicLeaf = request.Create(authority, DateTimeOffset.UtcNow.AddHours(-1), DateTimeOffset.UtcNow.AddDays(1), RandomNumberGenerator.GetBytes(16));
    using var leaf = publicLeaf.CopyWithPrivateKey(key);
    var pfx = Path.Combine(directory, "test-server.pfx"); File.WriteAllBytes(pfx, leaf.Export(X509ContentType.Pfx));
    var root = Path.Combine(directory, "test-authority.pem"); File.WriteAllText(root, authority.ExportCertificatePem());
    if (!OperatingSystem.IsWindows()) File.SetUnixFileMode(pfx, UnixFileMode.UserRead | UnixFileMode.UserWrite);
    return (pfx, root);
}
sealed class TestClock(DateTimeOffset initial) : TimeProvider
{
    long timestamp = initial.ToUnixTimeSeconds();
    public long Now => Interlocked.Read(ref timestamp);
    public override DateTimeOffset GetUtcNow() => DateTimeOffset.FromUnixTimeSeconds(Now);
    public void Advance(int seconds) => Interlocked.Add(ref timestamp, seconds);
}
sealed record Probe(string Address, Guid Id, string Token, bool Trusted);
