using System.Collections.Concurrent;
using System.IO.Pipes;
using System.Net.Sockets;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using Renci.SshNet;

namespace Organizer;

public sealed record GrantRecord(
    string Id,
    string ServerId,
    string Label,
    string[] Scopes,
    long Expires,
    string Token,
    int Generation,
    string Profile
)
{
    internal string Protocol { get; init; } = "";
    internal string Binding { get; init; } = "";
    internal string AuditLabel => Scopes is ["vault"] ? Label + " · Passwortmanager" : Label;
}

public sealed record Approval(
    string Id,
    string GrantId,
    string ServerId,
    string Label,
    string Command,
    long Expires,
    TaskCompletionSource<bool> Decision,
    string Kind,
    Func<WorkspaceData, object>? DesktopAction
);

public sealed partial class Broker(Workspace workspace) : IDisposable
{
    readonly ConcurrentDictionary<string, GrantRecord> grants = new();
    readonly CatalogImport catalog = new(workspace);
    readonly ConcurrentDictionary<string, Approval> pending = new();
    readonly ConcurrentDictionary<
        string,
        (string Server, string Host, int Port, string Fingerprint, string Algorithm, long Expires, int Generation)
    > scans = new();
    sealed record RunningJob(string ServerId, string? GrantId, CancellationTokenSource Cancellation);
    readonly ConcurrentDictionary<Guid, RunningJob> jobs = new();
    readonly SemaphoreSlim slots = new(3);
    readonly CancellationTokenSource lifetime = new();
    readonly string pipeName = "itop-" + Guid.NewGuid().ToString("N");

    public object State()
    {
        foreach (var g in grants.Values)
            if (!Active(g))
                Revoke(g.Id);
        return new
        {
            grants = grants.Values.Select(g => new
            {
                g.Id,
                g.ServerId,
                g.Label,
                g.Scopes,
                g.Expires,
                g.Protocol,
            }),
            pending = pending.Values.Select(p => new
            {
                p.Id,
                p.ServerId,
                p.Label,
                p.Command,
                p.Expires,
                p.Kind,
            }),
        };
    }

    public void Expire()
    {
        catalog.Expire();
        foreach (var g in grants.Values)
            if (!Active(g))
                Revoke(g.Id);
    }

    bool Active(GrantRecord g) =>
        grants.ContainsKey(g.Id)
        && workspace.Unlocked
        && g.Generation == workspace.Generation
        && g.Expires > DateTimeOffset.UtcNow.ToUnixTimeSeconds();

    public void Revoke(string id, bool audit = false)
    {
        if (grants.TryRemove(id, out var g))
        {
            catalog.Revoke(id);
            try
            {
                File.Delete(g.Profile);
            }
            catch (Exception cleanupError)
                when (cleanupError is IOException or UnauthorizedAccessException)
            { }
            foreach (var p in pending.Values.Where(p => p.GrantId == id))
            {
                p.Decision.TrySetResult(false);
                pending.TryRemove(p.Id, out _);
            }
        }
        CancelJobs(job => job.GrantId == id);
        if (audit && g is not null && workspace.Unlocked && g.Generation == workspace.Generation)
            workspace.Audit(g.ServerId, g.AuditLabel, "grant", "revoked", generation: g.Generation);
    }

    void CancelJobs(Func<RunningJob, bool> matches)
    {
        foreach (var job in jobs.Values.Where(matches))
        {
            try { job.Cancellation.Cancel(); }
            catch (ObjectDisposedException) { }
        }
    }

    public void RevokeServer(string id)
    {
        foreach (var g in grants.Values.Where(g => g.ServerId == id))
            Revoke(g.Id);
        CancelJobs(job => job.ServerId == id);
    }

    public void RevokeAll()
    {
        foreach (var id in grants.Keys)
            Revoke(id);
        foreach (var p in pending.Values)
            p.Decision.TrySetResult(false);
        pending.Clear();
        scans.Clear();
        catalog.Clear();
        CancelJobs(_ => true);
    }

    // Retired native RPC. Old desktop clients must not silently get another permission.
    public Task<object> GrantRead(JsonElement _) =>
        throw new InvalidOperationException("MCP-Leserechte wurden deaktiviert.");

    public object Grant(JsonElement a)
    {
        var id = Api.S(a, "serverId");
        var scopes = Api.D<string[]>(a, "scopes");
        if (id.Length == 0 || scopes.Length == 0 || scopes.Distinct().Count() != scopes.Length
            || scopes is not ["connect"] && scopes.Any(x => x is not "diagnostics" and not "git" and not "write"))
            throw new InvalidDataException("Ungültiger Freigabeumfang.");
        return CreateGrant(a, id, scopes);
    }

    public object GrantCatalog(JsonElement a)
    {
        string scope = a.TryGetProperty("scope", out _) ? Api.S(a, "scope") : "catalog";
        if (scope is not ("catalog" or "vault")) throw new InvalidDataException("Ungültiger Freigabeumfang.");
        return CreateGrant(a, "", [scope]);
    }

    object CreateGrant(JsonElement a, string id, string[] scopes)
    {
        string? created = null;
        var result = workspace.Read<object>(data =>
        {
            if (grants.Count >= 20) throw new InvalidOperationException("Höchstens 20 gleichzeitige Freigaben.");
            Validation.Text(Api.S(a, "label"), scopes is ["vault"] ? 200 - " · Passwortmanager".Length : 200, "Clientname", true);
            int generation = workspace.Generation;
            workspace.DemandOnlineRead();
            string protocol = "", binding = "";
            if (id.Length > 0)
            {
                var server = data.Servers.Single(s => s.Id == id && !s.Archived);
                protocol = scopes is ["connect"] ? Api.S(a, "protocol", server.Protocol) : "SSH";
                binding = ConnectionBinding(data, server, protocol, generation);
                if (scopes is not ["connect"])
                {
                    Validation.Target(server, true);
                    if (!data.Keys.Any(k => k.Id == server.KeyId && !k.Archived)
                        || !data.PrivateKeys.ContainsKey(server.KeyId)
                        || !data.HostPins.Any(p => p.Host == server.Host && p.Port == server.Port))
                        throw new InvalidDataException("Aktiver privater Schlüssel und bestätigter Hostschlüssel erforderlich.");
                }
            }
            int minutes = a.TryGetProperty("minutes", out var m) ? m.GetInt32() : 15;
            if (minutes is < 1 or > 60)
                throw new InvalidDataException("Freigabe: 1 bis 60 Minuten.");
            var token = Convert.ToHexString(RandomNumberGenerator.GetBytes(32));
            var grantId = Guid.NewGuid().ToString("N");
            var dir = Path.Combine(workspace.DirectoryPath, "clients");
            CryptoStore.SafePath(dir);
            Directory.CreateDirectory(dir);
            CryptoStore.Private(dir, true);
            var profile = Path.Combine(dir, grantId + ".json");
            var g = new GrantRecord(
                grantId,
                id,
                Api.S(a, "label", "KI-Client"),
                scopes,
                DateTimeOffset.UtcNow.ToUnixTimeSeconds() + minutes * 60,
                token,
                generation,
                profile
            ) { Protocol = protocol, Binding = binding };
            CryptoStore.WriteAtomic(
                profile,
                Encoding.UTF8.GetBytes(
                    Json.Write(
                        new
                        {
                            pipe = pipeName,
                            token,
                            id = grantId,
                        }
                    )
                )
            );
            if (!workspace.Unlocked || workspace.Generation != generation)
            {
                File.Delete(profile);
                throw new InvalidOperationException("APP_LOCKED");
            }
            grants[g.Id] = g;
            created = g.Id;
            var exe = Environment.ProcessPath!;
            return new
            {
                id = g.Id,
                profile,
                configuration = new { command = exe, args = new[] { "--mcp", profile } },
                expires = g.Expires,
            };
        });
        // Do not wait for a shared mutation while holding Workspace.Read's local gate.
        try
        {
            if (created is null || !grants.TryGetValue(created, out var grant) || !Active(grant))
                throw new InvalidOperationException("Freigabe wurde widerrufen.");
            workspace.Audit(id, grant.AuditLabel, "grant", "created", generation: grant.Generation);
            return result;
        }
        catch { if (created is not null) Revoke(created); throw; }
    }

    async Task RequestApproval(GrantRecord g, string kind, string display, Func<WorkspaceData, object>? desktopAction = null)
    {
        if (pending.Count >= 10) throw new InvalidOperationException("Zu viele offene Bestätigungen.");
        var id = Guid.NewGuid().ToString("N");
        var decision = new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously);
        var expires = Math.Min(g.Expires, DateTimeOffset.UtcNow.ToUnixTimeSeconds() + 120);
        pending[id] = new(id, g.Id, g.ServerId, g.Label, display, expires, decision, kind, desktopAction);
        try
        {
            if (!Active(g) || !await decision.Task.WaitAsync(TimeSpan.FromSeconds(120), lifetime.Token) || !Active(g))
                throw new InvalidOperationException("Anfrage abgelehnt oder abgelaufen.");
        }
        finally { pending.TryRemove(id, out _); }
    }

    // Only the native desktop caller receives a local launch instruction. The pipe
    // awaiting the decision above receives a Boolean, never the action or its target.
    public async Task<object> Decide(string id, bool allow)
    {
        if (!pending.TryRemove(id, out var p))
            throw new InvalidOperationException("Anfrage ist abgelaufen.");
        try
        {
            if (!grants.TryGetValue(p.GrantId, out var grant) || !Active(grant)
                || p.Expires <= DateTimeOffset.UtcNow.ToUnixTimeSeconds())
                throw new InvalidOperationException("Freigabe abgelaufen oder widerrufen.");
            if (allow && p.DesktopAction is not null) await workspace.VerifyTeamAccess();
            var action = p.Kind switch
            {
                "connect" => "open_connection",
                "vault" => "vault_open",
                "vault-save" => "vault_save",
                _ => "approval",
            };
            workspace.Audit(p.ServerId, grant.AuditLabel, action, allow ? "approved" : "denied", p.Command, grant.Generation);
            return workspace.Read<object>(d =>
            {
                if (!Active(grant) || p.Expires <= DateTimeOffset.UtcNow.ToUnixTimeSeconds())
                    throw new InvalidOperationException("Freigabe abgelaufen oder widerrufen.");
                object result = allow && p.DesktopAction is not null ? p.DesktopAction(d) : true;
                p.Decision.TrySetResult(allow);
                return result;
            });
        }
        catch { p.Decision.TrySetResult(false); throw; }
    }

    public async Task<object> Scan(string id)
    {
        await workspace.VerifyTeamAccess();
        var s = workspace.Read(d => Json.Clone(d.Servers.Single(s => s.Id == id)));
        Validation.Target(s);
        int generation = workspace.Generation;
        string? fingerprint = null;
        string algorithm = "";
        using var client = new SshClient(s.Host, s.Port, "it-organizer-host-check", "");
        client.ConnectionInfo.Timeout = TimeSpan.FromSeconds(10);
        client.HostKeyReceived += (_, e) =>
        {
            fingerprint = "SHA256:" + e.FingerPrintSHA256;
            algorithm = e.HostKeyName;
            e.CanTrust = false;
        };
        try
        {
            await client.ConnectAsync(lifetime.Token);
        }
        catch (Exception) when (fingerprint is not null) { }
        if (fingerprint is null)
            throw new IOException("Kein Hostschlüssel empfangen.");
        if (generation != workspace.Generation || !workspace.Unlocked)
            throw new InvalidOperationException("APP_LOCKED");
        var scan = Guid.NewGuid().ToString("N");
        scans[scan] = (
            s.Id,
            s.Host,
            s.Port,
            fingerprint,
            algorithm,
            Environment.TickCount64 + 300000,
            generation
        );
        return new
        {
            scanId = scan,
            host = s.Host,
            port = s.Port,
            fingerprint,
            notice = "Diesen Fingerprint über einen unabhängigen Zugang prüfen. Die Netzwerkantwort allein bestätigt die Identität nicht.",
        };
    }

    public object Confirm(string id, string fingerprint, bool confirmed)
    {
        if (!confirmed)
            throw new InvalidOperationException("Unabhängigen Vergleich ausdrücklich bestätigen.");
        if (
            !scans.TryRemove(id, out var scan)
            || scan.Expires < Environment.TickCount64
            || scan.Generation != workspace.Generation
            || scan.Fingerprint != fingerprint
        )
            throw new InvalidOperationException("Hostprüfung fehlt oder ist abgelaufen.");
        return workspace.Change(d =>
        {
            var s = d.Servers.Single(s => s.Id == scan.Server);
            if (s.Host != scan.Host || s.Port != scan.Port)
                throw new InvalidOperationException("Serverziel wurde geändert.");
            d.HostPins.RemoveAll(p => p.Host == s.Host && p.Port == s.Port);
            d.HostPins.Add(
                new(s.Host, s.Port, fingerprint, DateTimeOffset.UtcNow.ToUnixTimeSeconds(),
                    HostKeys.ValidAlgorithm(scan.Algorithm) && scan.Algorithm.Length > 0 ? scan.Algorithm : null)
            );
            RevokeServer(s.Id);
            return true;
        });
    }

    public async Task<object> Test(string id)
    {
        workspace.Audit(id, "Benutzer", "connection_test", "started");
        try
        {
            var result = await Execute(id, "true", null);
            workspace.Audit(id, "Benutzer", "connection_test", "completed");
            return result;
        }
        catch
        {
            if (workspace.Unlocked)
                workspace.Audit(id, "Benutzer", "connection_test", "failed");
            throw;
        }
    }

    static string Quote(string text) => "'" + text.Replace("'", "'\\''") + "'";

    async Task<object> Execute(string serverId, string command, GrantRecord? grant)
    {
        await workspace.VerifyTeamAccess();
        await slots.WaitAsync(lifetime.Token);
        var jobId = Guid.NewGuid();
        using var cancel = CancellationTokenSource.CreateLinkedTokenSource(lifetime.Token);
        cancel.CancelAfter(
            TimeSpan.FromSeconds(
                grant is null
                    ? 30
                    : Math.Max(
                        0.01,
                        Math.Min(30, grant.Expires - DateTimeOffset.UtcNow.ToUnixTimeSeconds())
                    )
            )
        );
        jobs[jobId] = new(serverId, grant?.Id, cancel);
        try
        {
            var d = workspace.Clone();
            var generation = workspace.Generation;
            var s = d.Servers.Single(s => s.Id == serverId);
            if (grant is not null) CheckBinding(d, s, "SSH", generation, grant.Binding);
            Validation.Target(s, true);
            if (s.Archived || s.Protocol != "SSH")
                throw new InvalidOperationException("Server ist nicht für SSH verfügbar.");
            var key = d.Keys.Single(k => k.Id == s.KeyId);
            if (key.Archived)
                throw new InvalidOperationException("Schlüssel ist archiviert.");
            var material = d.PrivateKeys[key.Id];
            var pin =
                d.HostPins.SingleOrDefault(p => p.Host == s.Host && p.Port == s.Port)
                ?? throw new InvalidOperationException("Hostschlüssel zuerst bestätigen.");
            using var stream = new MemoryStream(Encoding.UTF8.GetBytes(material.Pem));
            using var privateKey = new PrivateKeyFile(stream, material.Passphrase);
            using var client = new SshClient(s.Host, s.Port, s.User, privateKey);
            client.ConnectionInfo.Timeout = TimeSpan.FromSeconds(10);
            HostKeys.Apply(client, pin);
            if (grant is not null && !Active(grant))
                throw new InvalidOperationException("Freigabe abgelaufen.");
            await client.ConnectAsync(cancel.Token);
            if (generation != workspace.Generation || grant is not null && !Active(grant))
                throw new InvalidOperationException("APP_LOCKED");
            using var cmd = client.CreateCommand(command);
            cmd.CommandTimeout = TimeSpan.FromSeconds(25);
            var execution = cmd.ExecuteAsync(cancel.Token);
            async Task<string> ReadBounded(Stream output)
            {
                var buffer = new byte[4096];
                // Drain both streams to avoid blocking the channel. MCP jobs
                // discard output without accumulating or decoding it.
                using var result = grant is null ? new MemoryStream() : null;
                int total = 0;
                try
                {
                    while (true)
                    {
                        var n = await output.ReadAsync(buffer, cancel.Token);
                        if (n == 0) break;
                        total += n;
                        if (total > 65536)
                        {
                            cancel.Cancel();
                            throw new IOException("Befehlsausgabe überschreitet 64 KiB.");
                        }
                        result?.Write(buffer, 0, n);
                    }
                    return result is null ? "" : Encoding.UTF8.GetString(result.ToArray());
                }
                finally { CryptographicOperations.ZeroMemory(buffer); }
            }
            var stdout = ReadBounded(cmd.OutputStream);
            var stderr = ReadBounded(cmd.ExtendedOutputStream);
            await Task.WhenAll(execution, stdout, stderr);
            if (grant is not null) return new { ok = cmd.ExitStatus == 0 };
            return new
            {
                ok = cmd.ExitStatus == 0,
                exitCode = cmd.ExitStatus,
                stdout = await stdout,
                stderr = await stderr,
                checkedAt = DateTimeOffset.UtcNow.ToUnixTimeSeconds(),
            };
        }
        finally
        {
            jobs.TryRemove(jobId, out _);
            slots.Release();
        }
    }

    public async Task<object> CheckClient(string id)
    {
        if (!grants.TryGetValue(id, out var grant) || !Active(grant))
            throw new InvalidOperationException("Freigabe fehlt oder ist abgelaufen.");
        using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(5));
        await using var pipe = new NamedPipeClientStream(
            ".",
            pipeName,
            PipeDirection.InOut,
            PipeOptions.Asynchronous | PipeOptions.CurrentUserOnly
        );
        await pipe.ConnectAsync(2000, timeout.Token);
        await using var writer = new StreamWriter(pipe, new UTF8Encoding(false), 4096, true)
        {
            AutoFlush = true,
        };
        using var reader = new StreamReader(pipe, Encoding.UTF8, false, 4096, true);
        using var responses = new BoundedLineReader(reader, 200000);
        await writer.WriteLineAsync(
            Json.Write(
                new
                {
                    id = grant.Id,
                    token = grant.Token,
                    request = new
                    {
                        jsonrpc = "2.0",
                        id = 1,
                        method = "tools/list",
                    },
                }
            )
        );
        using var response = JsonDocument.Parse(
            await responses.Read(timeout.Token)
                ?? throw new IOException("MCP-Broker antwortet nicht.")
        );
        if (!Api.B(response.RootElement, "ok"))
            throw new IOException("MCP-Verbindungstest fehlgeschlagen.");
        var tools = response
            .RootElement.GetProperty("result")
            .GetProperty("result")
            .GetProperty("tools")
            .EnumerateArray()
            .Select(t => Api.S(t, "name"))
            .ToArray();
        return new
        {
            connected = true,
            tools,
            message = "Lokaler MCP-Broker antwortet. Die Konfiguration im externen KI-Client muss dort separat übernommen werden.",
        };
    }

    public void Start()
    {
        // A previous crash may leave unusable profiles. No grants survive process restart.
        var clientDirectory = Path.Combine(workspace.DirectoryPath, "clients");
        CryptoStore.SafePath(clientDirectory);
        if (Directory.Exists(clientDirectory))
            foreach (var path in Directory.GetFiles(clientDirectory, "*.json"))
            {
                if (
                    System.Text.RegularExpressions.Regex.IsMatch(
                        Path.GetFileName(path),
                        "^[a-f0-9]{32}\\.json$"
                    )
                )
                {
                    CryptoStore.SafePath(path);
                    File.Delete(path);
                }
            }

        _ = Listen(lifetime.Token);
    }

    async Task Listen(CancellationToken stopping)
    {
        const int maxClients = 10;
        NamedPipeServerStream OpenListener() => new(
            pipeName, PipeDirection.InOut, maxClients + 1, PipeTransmissionMode.Byte,
            PipeOptions.Asynchronous | PipeOptions.CurrentUserOnly
        );

        var clients = new List<Task>(maxClients);
        NamedPipeServerStream? listener = null;
        try
        {
            while (!stopping.IsCancellationRequested)
            {
                if (clients.Count == maxClients)
                    await Task.WhenAny(clients).WaitAsync(stopping);
                clients.RemoveAll(client => client.IsCompleted);
                try
                {
                    listener ??= OpenListener();
                    await listener.WaitForConnectionAsync(stopping);
                    var connected = listener;
                    // Unix removes the shared listening socket when the last instance closes.
                    // Keep the next listener alive even if the request completes synchronously.
                    listener = OpenListener();
                    clients.Add(HandlePipe(connected));
                }
                catch (Exception e) when (e is IOException or SocketException or UnauthorizedAccessException)
                {
                    listener?.Dispose();
                    listener = null;
                    await Task.Delay(200, stopping);
                }
            }
        }
        finally
        {
            listener?.Dispose();
        }
    }

    async Task HandlePipe(NamedPipeServerStream pipe)
    {
        await using (pipe)
        {
            try
            {
                using var reader = new StreamReader(pipe, Encoding.UTF8, false, 4096, true);
                await using var writer = new StreamWriter(pipe, new UTF8Encoding(false), 4096, true)
                {
                    AutoFlush = true,
                };
                using var timeout = CancellationTokenSource.CreateLinkedTokenSource(lifetime.Token);
                timeout.CancelAfter(TimeSpan.FromMinutes(3));
                using var requests = new BoundedLineReader(reader, 100000);
                var line = await requests.Read(timeout.Token);
                if (line is null)
                    return;
                var request = JsonDocument.Parse(line).RootElement;
                var id = Api.S(request, "id");
                var token = Api.S(request, "token");
                if (
                    !grants.TryGetValue(id, out var grant)
                    || !Active(grant)
                    || !CryptographicOperations.FixedTimeEquals(
                        Encoding.UTF8.GetBytes(grant.Token),
                        Encoding.UTF8.GetBytes(token)
                    )
                )
                    throw new InvalidOperationException("Freigabe ungültig oder abgelaufen.");
                var result = await Mcp(grant, request.GetProperty("request"));
                await writer.WriteLineAsync(Json.Write(new { ok = true, result }));
            }
            catch (Exception)
            {
                // No validation, filesystem, network or team error may disclose local data.
                try
                {
                    await using var writer = new StreamWriter(
                        pipe,
                        new UTF8Encoding(false),
                        4096,
                        true
                    )
                    {
                        AutoFlush = true,
                    };
                    await writer.WriteLineAsync(Json.Write(new { ok = false, error = "Anfrage abgelehnt, ungültig oder abgelaufen." }));
                }
                catch (Exception cleanupError)
                    when (cleanupError is IOException or UnauthorizedAccessException)
                { }
            }
        }
    }

    async Task<object> Mcp(GrantRecord g, JsonElement r)
    {
        workspace.DemandReadableTeam();
        var id = r.TryGetProperty("id", out var i)
            ? i.Clone()
            : JsonDocument.Parse("null").RootElement;
        string method = Api.S(r, "method");
        if (method == "initialize")
            return new
            {
                jsonrpc = "2.0",
                id,
                result = new
                {
                    protocolVersion = "2025-06-18",
                    capabilities = new { tools = new { } },
                    serverInfo = new { name = "IT-Organizer Pro", version = Updates.Current },
                },
            };
        if (method == "tools/list")
        {
            var list = new List<object>();
            if (g.Scopes.Contains("catalog"))
                list.AddRange(CatalogTools());
            if (g.Scopes.Contains("vault"))
                list.AddRange(VaultTools());
            if (g.Scopes.Contains("connect"))
                list.Add(new
                {
                    name = "open_connection",
                    description = "Gespeicherte Verbindung nach Bestätigung auf dem lokalen Desktop öffnen. Keine Sitzungsausgaben.",
                    inputSchema = new { type = "object", properties = new { }, additionalProperties = false },
                });
            if (g.Scopes.Contains("diagnostics"))
                list.Add(
                    new
                    {
                        name = "diagnostics",
                        description = "uname, uptime und df ausführen, nur Erfolg melden",
                        inputSchema = new
                        {
                            type = "object",
                            properties = new { },
                            additionalProperties = false,
                        },
                    }
                );
            if (g.Scopes.Contains("git"))
                list.Add(
                    new
                    {
                        name = "git_status",
                        description = "Git-Status für eine Repository-ID prüfen, nur Erfolg melden",
                        inputSchema = new
                        {
                            type = "object",
                            properties = new { repositoryId = new { type = "string" } },
                            required = new[] { "repositoryId" },
                            additionalProperties = false,
                        },
                    }
                );
            if (g.Scopes.Contains("write"))
                list.Add(
                    new
                    {
                        name = "request_change",
                        description = "Befehl zur Einzelbestätigung in der App vorlegen, nur Erfolg melden",
                        inputSchema = new
                        {
                            type = "object",
                            properties = new
                            {
                                command = new { type = "string", maxLength = 8192 },
                            },
                            required = new[] { "command" },
                            additionalProperties = false,
                        },
                    }
                );
            return new
            {
                jsonrpc = "2.0",
                id,
                result = new { tools = list },
            };
        }
        if (method == "ping")
            return new
            {
                jsonrpc = "2.0",
                id,
                result = new { },
            };
        if (method != "tools/call")
            throw new InvalidOperationException("Unbekannte MCP-Methode.");
        var p = r.GetProperty("params");
        var name = Api.S(p, "name");
        var args = p.TryGetProperty("arguments", out var arguments)
            ? arguments
            : JsonDocument.Parse("{}").RootElement;
        object result;
        string command = "";
        if (!Active(g)) throw new InvalidOperationException("Freigabe wurde widerrufen.");
        if (g.Scopes is ["catalog"])
        {
            result = name switch
            {
                "catalog_preview_import" => catalog.Preview(g, args),
                "catalog_apply_import" => await ApplyCatalog(g, args),
                _ => throw new InvalidOperationException("Werkzeug ist nicht freigegeben."),
            };
            // A lock or revocation may have raced a large preview.
            if (!Active(g)) catalog.Revoke(g.Id);
        }
        else if (g.Scopes is ["connect"] && name == "open_connection")
            result = await RequestConnection(g, args);
        else if (g.Scopes is ["vault"])
            result = await RequestVault(g, name, args);
        else
        {
            if (name == "diagnostics" && g.Scopes.Contains("diagnostics"))
                command = "uname -a; uptime; df -h";
            else if (name == "git_status" && g.Scopes.Contains("git"))
            {
                var repo = workspace.Read(d =>
                    Json.Clone(
                        d.Servers.Single(s => s.Id == g.ServerId)
                            .Repositories.Single(r => r.Id == Api.S(args, "repositoryId"))
                    )
                );
                if (!repo.Path.StartsWith('/'))
                    throw new InvalidOperationException("Absoluter Checkout-Pfad fehlt.");
                command =
                    "git -c core.fsmonitor=false -C "
                    + Quote(repo.Path)
                    + " status --short --branch; git -c core.fsmonitor=false -C "
                    + Quote(repo.Path)
                    + " log -5 --oneline";
            }
            else if (name == "request_change" && g.Scopes.Contains("write"))
            {
                command = Api.S(args, "command");
                Validation.Text(command, 8192, "Befehl", true);
                await RequestApproval(g, "command", command);
            }
            else
                throw new InvalidOperationException("Werkzeug ist nicht freigegeben.");
            if (!Active(g))
                throw new InvalidOperationException("Freigabe wurde widerrufen.");
            workspace.Audit(g.ServerId, g.Label, name, "started", command, g.Generation);
            try
            {
                result = await Execute(g.ServerId, command, g);
                workspace.Audit(g.ServerId, g.Label, name, "completed", command, g.Generation);
            }
            catch
            {
                if (workspace.Unlocked)
                    workspace.Audit(g.ServerId, g.Label, name, "failed", command, g.Generation);
                throw;
            }
        }
        if (!Active(g)) throw new InvalidOperationException("Freigabe wurde widerrufen.");
        return new
        {
            jsonrpc = "2.0",
            id,
            result = new
            {
                content = new[] { new { type = "text", text = Json.Write(result) } },
                isError = false,
            },
        };
    }

    async Task<object> ApplyCatalog(GrantRecord g, JsonElement args)
    {
        var plan = catalog.Take(g, Api.S(args, "previewId"));
        await RequestApproval(g, "catalog", plan.Display);
        if (plan.Expires <= Environment.TickCount64) throw new InvalidOperationException("Importvorschau abgelaufen.");
        await workspace.VerifyTeamAccess();
        foreach (var serverId in catalog.Apply(plan, () => Active(g)))
            RevokeServer(serverId);
        return new { saved = true };
    }

    static IEnumerable<object> CatalogTools()
    {
        object String() => new { type = "string" };
        object Obj(Dictionary<string, object> properties, string[] required) =>
            new { type = "object", properties, required, additionalProperties = false };
        object Array(object items) => new { type = "array", items, maxItems = 100 };
        object Tool(string name, string description, object schema) => new { name, description, inputSchema = schema };
        var note = Obj(new() { ["id"] = String(), ["title"] = String(), ["text"] = String(), ["source"] = String() }, ["id", "title", "text"]);
        var server = new Dictionary<string, object>();
        foreach (var field in new[] { "id", "name", "host", "user", "protocol", "project", "environment", "os", "role", "purpose", "owner", "network", "keyId" })
            server[field] = String();
        server["port"] = new { type = "integer", minimum = 1, maximum = 65535 };
        server["services"] = Array(String()); server["notes"] = Array(note);
        var key = Obj(new() { ["id"] = String(), ["name"] = String(), ["publicKey"] = String() }, ["id", "name", "publicKey"]);
        var batch = Obj(new() { ["servers"] = Array(Obj(server, ["id"])), ["keys"] = Array(key) }, []);
        yield return Tool("catalog_preview_import", "Lokale Importvorschau vorbereiten. Neue Server benötigen ID, Name und Host. Bei Aktualisierungen ID angeben und host, port, user, protocol und keyId weglassen. Keine Geheimnisse in Notizen eintragen.",
            Obj(new() { ["batch"] = batch }, ["batch"]));
        yield return Tool("catalog_apply_import", "Vorschau einmalig übernehmen; wartet auf ausdrückliche Bestätigung der Änderungen in der App. Geänderter Bestand erfordert eine neue Vorschau.",
            Obj(new() { ["previewId"] = String() }, ["previewId"]));
    }

    public void Dispose()
    {
        lifetime.Cancel();
        RevokeAll();
        lifetime.Dispose();
    }
}
