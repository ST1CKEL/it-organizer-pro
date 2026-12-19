using System.Buffers.Binary;
using System.Diagnostics;
using System.Globalization;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

namespace Organizer;

// Workspace gate precedes the session gate. Neither is held during any pipe or network I/O.
internal sealed class RdpSessions(Workspace workspace, Func<ProcessStartInfo>? workerFactory)
{
    const int MaxSessions = 6;
    const int MaxField = 65_536;
    readonly object gate = new();
    readonly Dictionary<string, Session> sessions = [];
    // A disconnected tab loses its token immediately. Keep its process tracked
    // until the transport has closed, including across lock and backend EOF.
    readonly Dictionary<string, Task<bool>> closing = [];
    readonly Dictionary<string, Challenge> challenges = [];
    sealed record Challenge(string Fingerprint, string Binding, long Expires);
    // Only the private desktop bridge opts into a raw payload after the JSON line.
    internal sealed record BinaryFrame(string SessionId, int Width, int Height,
        int X, int Y, int PatchWidth, int PatchHeight,
        [property: System.Text.Json.Serialization.JsonIgnore] byte[] Pixels)
    {
        public int PayloadLength => Pixels.Length;
    }

    sealed class Session(string id, bool quick, bool extended)
    {
        internal readonly string Id = id;
        internal readonly string Token = Guid.NewGuid().ToString("N");
        internal Process? Worker;
        internal byte[]? PendingLogin;
        internal bool LoginSent;
        internal int Width, Height;
        internal readonly bool Quick = quick, Extended = extended;
        internal bool HasFrame;
        internal string? Login, GatewayLogin;
        internal bool Busy = true;
        internal TaskCompletionSource? PipeReleased;
    }

    internal static string WorkerPath => Path.Combine(AppContext.BaseDirectory, OperatingSystem.IsWindows() ? "itop-rdp.exe" : "itop-rdp");
    internal bool Available
    {
        get
        {
            if (workerFactory is not null) return true;
            if (OperatingSystem.IsLinux() && LinuxRdpWorker.Embedded) return LinuxRdpWorker.Executable != null;
            try
            {
                CryptoStore.SafePath(WorkerPath);
                return File.Exists(WorkerPath) && (OperatingSystem.IsWindows() || (File.GetUnixFileMode(WorkerPath)
                    & (UnixFileMode.UserExecute | UnixFileMode.GroupExecute | UnixFileMode.OtherExecute)) != 0);
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { return false; }
        }
    }

    Process Start(Session s)
    {
        if (!Available) throw new InvalidOperationException("Das integrierte RDP-Modul ist nicht installiert.");
        var start = workerFactory?.Invoke() ?? new ProcessStartInfo(
            OperatingSystem.IsLinux() && LinuxRdpWorker.Embedded ? LinuxRdpWorker.Executable! : WorkerPath)
        { WorkingDirectory = AppContext.BaseDirectory };
        start.UseShellExecute = false;
        start.CreateNoWindow = true;
        start.RedirectStandardInput = start.RedirectStandardOutput = start.RedirectStandardError = true;
        start.StandardInputEncoding = new UTF8Encoding(false);
        var process = Process.Start(start) ?? throw new IOException("RDP-Modul konnte nicht gestartet werden.");
        _ = DiscardErrors(process.StandardError.BaseStream);
        // Process.Start may wait for a cold executable scan. Keep the session
        // gate free so a close, lock or profile change can revoke this request.
        lock (gate)
        {
            if (sessions.GetValueOrDefault(s.Id) == s)
            {
                s.PendingLogin = null; // Open now owns the write and zeroes the buffer.
                return s.Worker = process;
            }
        }

        // Revoked before publication. No login bytes have reached this worker.
        Kill(process);
        process.Dispose();
        throw Stale();
    }

    static async Task DiscardErrors(Stream errors)
    {
        try { await errors.CopyToAsync(Stream.Null); }
        catch (Exception ex) when (ex is IOException or ObjectDisposedException) { }
    }

    // Optional form values only protect against stale UI snapshots. Only the
    // currently unlocked server records supply addresses to the worker.
    static void CheckEndpoints(RdpProfiles.Route route, JsonElement args)
    {
        void Check(string host, string port, Server? server)
        {
            if (args.TryGetProperty(host, out var h) && (h.ValueKind != JsonValueKind.String || h.GetString() != (server?.Host ?? ""))
                || args.TryGetProperty(port, out var p) && (p.ValueKind != JsonValueKind.Number || !p.TryGetInt32(out var n) || n != (server?.Port ?? 0)))
                throw new InvalidOperationException("Das RDP-Ziel wurde geändert. Adresse erneut prüfen.");
        }
        Check("host", "port", route.Target);
        Check("gatewayHost", "gatewayPort", route.Gateway);
    }

    internal bool SaveProfile(WorkspaceData d, JsonElement args)
    {
        var id = Api.S(args, "id");
        var profile = new RdpProfile(Api.S(args, "credentialId"), Api.S(args, "gatewayId"),
            Api.S(args, "gatewayCredentialId"), Api.S(args, "fingerprint").ToUpperInvariant());
        var route = new RdpProfiles(d).Resolve(id, profile);
        CheckEndpoints(route, args);
        var binding = route.Binding;
        lock (gate)
        {
            if (Api.B(args, "confirmed") && (!challenges.TryGetValue(id, out var challenge)
                || challenge.Expires <= Environment.TickCount64 || challenge.Binding != binding
                || challenge.Fingerprint != profile.Fingerprint))
                throw new InvalidOperationException("Zertifikatsprüfung ist nicht mehr aktuell. Erneut verbinden.");
            route.Target.Rdp = profile == new RdpProfile() ? null : profile with { Binding = binding };
            challenges.Remove(id);
        }
        return true;
    }

    static void Kill(Process process)
    {
        try { if (!process.HasExited) process.Kill(); }
        catch (Exception ex) when (ex is InvalidOperationException or System.ComponentModel.Win32Exception) { }
    }

    static async Task<bool> Finish(Process process, Task pipeReleased, bool connected, bool loginSent)
    {
        using (process)
        using (var deadline = new CancellationTokenSource(TimeSpan.FromSeconds(3)))
        using (deadline.Token.Register(() => Kill(process)))
        {
            try
            {
                // Before READY no input can follow the login. EOF tells the
                // worker to cancel FreeRDP and close the gateway transport.
                // Do this before waiting for Open, which is awaiting the header.
                if (!connected && loginSent)
                    process.StandardInput.Close();
                // The in-flight reader must consume the whole frame. Otherwise the
                // worker can block on stdout before seeing the disconnect command.
                await pipeReleased.WaitAsync(deadline.Token);
                if (connected && !process.HasExited)
                    await process.StandardInput.BaseStream.WriteAsync(new byte[] { 4, 0, 0, 0, 0, 0, 0, 0 }, deadline.Token);
                await process.WaitForExitAsync(deadline.Token);
                return !deadline.IsCancellationRequested && (!connected || process.ExitCode == 0);
            }
            catch (Exception ex) when (ex is IOException or InvalidOperationException or OperationCanceledException)
            {
                Kill(process);
                try { await process.WaitForExitAsync().WaitAsync(TimeSpan.FromMilliseconds(500)); }
                catch (Exception wait) when (wait is InvalidOperationException or TimeoutException) { }
                return false;
            }
        }
    }

    // Called with gate held. Never wait for pipe or transport I/O under this lock.
    void Stop(Session s)
    {
        if (sessions.GetValueOrDefault(s.Id) != s) return;
        sessions.Remove(s.Id);
        if (s.Worker is not { } process)
        {
            // A blocked Process.Start must not retain an encoded password after lock.
            if (s.PendingLogin is { } pending) CryptographicOperations.ZeroMemory(pending);
            return;
        }
        // Never race closing stdin against a partial write of credentials.
        bool connected = s.Width != 0;
        if (!s.LoginSent) Kill(process);
        if (s.Busy) s.PipeReleased = new(TaskCreationOptions.RunContinuationsAsynchronously);
        closing.Add(s.Id, Task.Run(async () =>
        {
            try { return await Finish(process, s.PipeReleased?.Task ?? Task.CompletedTask, connected, s.LoginSent); }
            finally { lock (gate) closing.Remove(s.Id); }
        }));
    }

    void ReleaseAndStop(Session s)
    {
        lock (gate)
        {
            s.Busy = false;
            s.PipeReleased?.TrySetResult();
            Stop(s);
        }
    }

    static InvalidOperationException DisconnectFailed() =>
        new("Das RDP-Modul konnte die Verbindung nicht regulär trennen. Bitte den Sitzungsstatus am Server prüfen.");

    internal async Task<bool> Close(JsonElement args)
    {
        Task<bool> stopped;
        lock (gate)
        {
            var s = args.TryGetProperty("sessionId", out _)
                ? sessions.Values.FirstOrDefault(x => x.Token == Api.S(args, "sessionId"))
                : sessions.GetValueOrDefault(Api.S(args, "id"));
            if (s is null) return false;
            Stop(s);
            stopped = closing.GetValueOrDefault(s.Id, Task.FromResult(true));
        }
        if (!await stopped)
            throw DisconnectFailed();
        return true;
    }

    internal Task Drain()
    {
        lock (gate) return Task.WhenAll(closing.Values);
    }

    internal void StopAll()
    {
        lock (gate)
        {
            challenges.Clear();
            foreach (var s in sessions.Values.ToArray()) Stop(s);
        }
    }

    internal void Reconcile(WorkspaceData before, WorkspaceData after)
    {
        bool AccountUnchanged(string? id, string server)
        {
            if (string.IsNullOrEmpty(id)) return true;
            var old = before.Credentials.FirstOrDefault(c => c.Id == id);
            var next = after.Credentials.FirstOrDefault(c => c.Id == id);
            return old is not null && next is { Kind: "password", RepositoryId: "" }
                && next.AssignedTo(server) && old.Username == next.Username && old.Secret == next.Secret;
        }
        lock (gate)
        {
            foreach (var id in sessions.Keys.Concat(challenges.Keys).ToArray())
            {
                var active = sessions.GetValueOrDefault(id);
                if (active?.Quick == true) continue;
                var old = before.Servers.FirstOrDefault(s => s.Id == id);
                var next = after.Servers.FirstOrDefault(s => s.Id == id);
                if (old is not null && next is { Archived: false, Protocol: "RDP" }
                    && old.Host == next.Host && old.Port == next.Port && old.User == next.User && old.Rdp == next.Rdp
                    && AccountUnchanged(active?.Login ?? old.Rdp?.CredentialId, id)
                    && AccountUnchanged(active?.GatewayLogin ?? old.Rdp?.GatewayCredentialId, old.Rdp?.GatewayId ?? ""))
                    continue;
                challenges.Remove(id);
                if (sessions.TryGetValue(id, out var current)) Stop(current);
            }
        }
    }

    static InvalidOperationException Stale() => new("RDP-Sitzung wurde beendet. Erneut verbinden.");
    void Current(Session s)
    {
        if (sessions.GetValueOrDefault(s.Id) != s) throw Stale();
    }

    static RdpProfiles.Route QuickRoute(WorkspaceData data, JsonElement args, string id)
    {
        if (!id.StartsWith("quick-rdp-", StringComparison.Ordinal) || id.Length > 60
            || data.Servers.Any(server => server.Id == id)
            || new[] { "credentialId", "gatewayCredentialId", "gatewayId", "gatewayHost" }
                .Any(key => Api.S(args, key).Length != 0))
            throw new InvalidDataException("Schnellverbindungen benötigen eine eigene manuelle Anmeldung.");
        var host = Api.S(args, "host");
        var pin = Api.S(args, "fingerprint").ToUpperInvariant();
        if (!args.TryGetProperty("port", out var p) || p.ValueKind != JsonValueKind.Number || !p.TryGetInt32(out var port)
            || pin.Length > 0 && (pin.Length != 64 || !pin.All(Uri.IsHexDigit)))
            throw new InvalidDataException("RDP-Port oder Fingerabdruck ungültig.");
        var server = new Server { Id = id, Host = host, Port = port, Protocol = "RDP", User = Api.S(args, "username"),
            Rdp = new RdpProfile(Fingerprint: pin) };
        _ = RdpProfiles.Host(server);
        return new(server, null, null, null);
    }

    // One layout per login or batch. The C worker accepts the same bounded range.
    static void Layout(JsonElement layout, Span<byte> buffer, bool initial)
    {
        int Number(string name) => layout.ValueKind == JsonValueKind.Object
            && layout.TryGetProperty(name, out var item) && item.ValueKind == JsonValueKind.Number
            && item.TryGetInt32(out var n) ? n : 0;
        var width = Number("width");
        var height = Number("height");
        var count = Number("monitors");
        if (count is not (1 or 2) || width < 320 * count || height < 240
            || width > 8192 || height > 8192 || width * height > 4_000_000 || width % (2 * count) != 0)
            throw new InvalidDataException("Ungültige Bildschirmaufteilung für RDP.");
        if (initial) {
            "RDP2"u8.CopyTo(buffer);
            BinaryPrimitives.WriteUInt16LittleEndian(buffer[8..], (ushort)count);
            BinaryPrimitives.WriteUInt16LittleEndian(buffer[10..], (ushort)(Api.B(layout, "dynamic") ? 1 : 0));
        } else {
            BinaryPrimitives.WriteUInt16LittleEndian(buffer, 5);
            BinaryPrimitives.WriteUInt16LittleEndian(buffer[2..], (ushort)count);
        }
        BinaryPrimitives.WriteUInt16LittleEndian(buffer[4..], (ushort)width);
        BinaryPrimitives.WriteUInt16LittleEndian(buffer[6..], (ushort)height);
    }

    static byte[] Login(RdpProfiles.Route route, JsonElement args)
    {
        var username = route.Login is null ? Api.S(args, "username", route.User) : route.User;
        Validation.Text(username, 500, "RDP-Benutzer", true);
        var fields = new[]
        {
            RdpProfiles.Host(route.Target), route.Target.Port.ToString(CultureInfo.InvariantCulture), username,
            route.Login?.Secret ?? Api.S(args, "password"), route.Target.Rdp?.Fingerprint ?? "",
            route.Gateway is { } gateway ? RdpProfiles.Host(gateway) : "",
            route.Gateway?.Port.ToString(CultureInfo.InvariantCulture) ?? "0",
            route.GatewayUser, route.GatewayLogin?.Secret ?? "",
        };
        if (fields[3].Length == 0 || fields.Any(f => f.Contains('\0') || Encoding.UTF8.GetByteCount(f) > MaxField))
            throw new InvalidDataException("RDP-Anmeldedaten fehlen oder sind ungültig.");
        // Older Windows workers reject this marker as an oversized host field,
        // so a mixed installation cannot silently skip the revocation policy.
        int prefix = OperatingSystem.IsWindows() ? 4 : 0;
        bool extended = args.TryGetProperty("layout", out var layout);
        int offset = prefix + (extended ? 12 : 0);
        var bytes = new byte[offset + fields.Length * 4 + fields.Sum(Encoding.UTF8.GetByteCount)];
        try
        {
            if (prefix != 0) "CRL1"u8.CopyTo(bytes);
            if (extended) Layout(layout, bytes.AsSpan(prefix), true);
            foreach (var field in fields)
            {
                var length = Encoding.UTF8.GetBytes(field, bytes.AsSpan(offset + 4));
                BinaryPrimitives.WriteInt32LittleEndian(bytes.AsSpan(offset), length);
                offset += length + 4;
            }
            return bytes;
        }
        catch { CryptographicOperations.ZeroMemory(bytes); throw; }
    }

    // The desktop bridge can show context without forwarding worker output, a
    // server ID, a hostname or any part of either credential to the diagnostic.
    internal sealed record Diagnosis(uint Code, bool ViaGateway);
    internal sealed class ConnectionFailure(uint code, bool viaGateway, string message)
        : InvalidOperationException(message)
    {
        internal Diagnosis? Details { get; } = code is >= 1 and <= 21 ? new(code, viaGateway) : null;
    }

    static async Task<(uint Kind, uint A, uint B)> Header(Stream stream, bool viaGateway = false)
    {
        var bytes = new byte[12];
        await stream.ReadExactlyAsync(bytes);
        var kind = BinaryPrimitives.ReadUInt32LittleEndian(bytes);
        var a = BinaryPrimitives.ReadUInt32LittleEndian(bytes.AsSpan(4));
        var b = BinaryPrimitives.ReadUInt32LittleEndian(bytes.AsSpan(8));
        if (kind == 5 && a != 8)
            throw new ConnectionFailure(a, viaGateway, a switch
            {
                1 when OperatingSystem.IsWindows() => "RDP-Start fehlgeschlagen. Ziel, Anmeldedaten und Version des RDP-Moduls prüfen.",
                1 => "RDP-Anmeldedaten oder Verbindungsziel prüfen.",
                2 when viaGateway => "Die RDP-Verbindung über das RD-Gateway ist fehlgeschlagen. Prüfe beide Adressen, Ports und Anmeldedaten.",
                2 => "Keine Verbindung zum RDP-Server. Prüfe Adresse, Port und Anmeldedaten.",
                3 => "Die RDP-Sitzung wurde beendet.",
                4 => "Die Auflösung der RDP-Sitzung wird nicht unterstützt.",
                5 => "Das Zertifikat des RD-Gateways ist nicht vertrauenswürdig. Zertifikatskette prüfen lassen.",
                6 => "Das RDP-Zertifikat stimmt nicht mit dem bestätigten Fingerabdruck überein.",
                7 => "Eine Umleitung auf einen anderen RDP-Server wurde abgelehnt.",
                9 => "Das Zertifikat des RDP-Servers ist nicht vertrauenswürdig. Zertifikatskette prüfen lassen.",
                10 => "Das Zertifikat des RDP-Servers oder seines Ausstellers wurde widerrufen. Zertifikat ersetzen lassen.",
                11 => "Das Zertifikat des RD-Gateways oder seines Ausstellers wurde widerrufen. Zertifikat ersetzen lassen.",
                12 => "Sperrstatus des RDP-Servers unbekannt. Aktuelle Sperrliste in Windows bereitstellen lassen.",
                13 => "Sperrstatus des RD-Gateways unbekannt. Aktuelle Sperrliste in Windows bereitstellen lassen.",
                14 => "Zertifikat des RDP-Servers ist abgelaufen oder noch nicht gültig. Systemzeit und Laufzeit prüfen.",
                15 => "Zertifikat des RD-Gateways ist abgelaufen oder noch nicht gültig. Systemzeit und Laufzeit prüfen.",
                16 => "Der Name des RDP-Servers passt nicht zum Zertifikat. Serveradresse prüfen.",
                17 => "Der Name des RD-Gateways passt nicht zum Zertifikat. Gateway-Adresse prüfen.",
                18 => "Der Anzeigetreiber am RDP-Server konnte die Sitzung nicht starten. Mit fester Auflösung erneut verbinden. Bei erneutem Fehler die Remotesitzung am Server prüfen lassen.",
                19 => "Das RD-Gateway hat den Zugriff verweigert. Prüfe, ob dein Gateway-Konto für diesen Server berechtigt ist.",
                20 => "Das RD-Gateway hat nicht rechtzeitig geantwortet. Lass die Wartezeit am Gateway prüfen, bei zentraler Anmeldung auch am NPS.",
                21 => "Über das RD-Gateway kam keine Verbindung zum RDP-Server zustande. Prüfe die Freigabe und die Erreichbarkeit des Ziels.",
                _ => "RDP-Verbindung fehlgeschlagen. Ziel, Gateway und Anmeldedaten prüfen.",
            });
        if (kind is 1 or 2 && (a is 0 or > 8192 || b is 0 or > 8192 || (ulong)a * b > 4_000_000))
            throw new InvalidDataException("Ungültige RDP-Bildgröße.");
        return (kind, a, b);
    }

    internal async Task<object> Open(JsonElement args)
    {
        var id = Api.S(args, "id");
        var s = new Session(id, Api.B(args, "quick"), args.TryGetProperty("layout", out _));
        var previousClose = workspace.Read(d =>
        {
            lock (gate)
            {
                if (sessions.ContainsKey(id)) throw new InvalidOperationException("RDP-Verbindung bereits geöffnet.");
                if (!closing.ContainsKey(id) && sessions.Keys.Union(closing.Keys).Count() >= MaxSessions)
                    throw new InvalidOperationException("Höchstens sechs gleichzeitige RDP-Sitzungen.");
                if (s.Quick) _ = QuickRoute(d, args, id);
                else if (!d.Servers.Any(server => server.Id == id && server.Protocol == "RDP" && !server.Archived))
                    throw new InvalidOperationException("Einen aktiven RDP-Server auswählen.");
                if (s.Quick && Api.S(args, "fingerprint").Length > 0)
                {
                    if (!Api.B(args, "confirmed") || !challenges.TryGetValue(id, out var challenge)
                        || challenge.Expires <= Environment.TickCount64 || challenge.Binding != QuickRoute(d, args, id).Binding
                        || challenge.Fingerprint != Api.S(args, "fingerprint").ToUpperInvariant())
                        throw new InvalidOperationException("RDP-Zertifikat erneut prüfen.");
                }
                challenges.Remove(id);
                sessions.Add(id, s);
                return closing.GetValueOrDefault(id, Task.FromResult(true));
            }
        });
        try
        {
            await Task.Yield();
            if (!await previousClose) throw DisconnectFailed();
            await workspace.VerifyTeamAccess();
            var (binding, bytes, viaGateway) = workspace.Read(d =>
            {
                lock (gate)
                {
                    Current(s);
                    var profile = s.Quick ? null : d.Servers.Single(server => server.Id == id).Rdp;
                    var route = s.Quick ? QuickRoute(d, args, id) : new RdpProfiles(d).Resolve(id, profile ?? new(),
                        args.TryGetProperty("credentialId", out _) ? Api.S(args, "credentialId") : null,
                        args.TryGetProperty("gatewayCredentialId", out _) ? Api.S(args, "gatewayCredentialId") : null);
                    Broker.CheckBinding(d, route.Target, "RDP", workspace.Generation, Api.S(args, "mcpBinding"));
                    CheckEndpoints(route, args);
                    if (profile is not null && profile.Binding != route.Binding) throw Stale();
                    s.Login = route.Login?.Id;
                    s.GatewayLogin = route.GatewayLogin?.Id;
                    s.PendingLogin = Login(route, args);
                    return (route.Binding, s.PendingLogin, route.Gateway is not null);
                }
            });
            Process worker;
            // There is no single deadline covering process creation, the
            // gateway's MFA challenge and target logon. FreeRDP bounds its
            // network operations. Stop interrupts a pending login via the pipe.
            try
            {
                worker = Start(s);
                await worker.StandardInput.BaseStream.WriteAsync(bytes);
                lock (gate) { Current(s); s.LoginSent = true; }
            }
            finally { CryptographicOperations.ZeroMemory(bytes); }
            var output = worker.StandardOutput.BaseStream;
            var (kind, width, height) = await Header(output, viaGateway);
            if (kind == 4)
            {
                var hash = new byte[64];
                await output.ReadExactlyAsync(hash);
                var certificate = Encoding.ASCII.GetString(hash).ToUpperInvariant();
                if (!certificate.All(Uri.IsHexDigit)) throw new InvalidDataException("Ungültiger RDP-Fingerabdruck.");
                lock (gate)
                {
                    Current(s);
                    if (challenges.Count >= MaxSessions) challenges.Remove(challenges.Keys.First());
                    challenges[id] = new(certificate, binding, Environment.TickCount64 + 300_000);
                    Stop(s);
                }
                return new { id, certificate };
            }
            if (kind != 1) throw new InvalidDataException("Ungültige Antwort des RDP-Moduls.");
            lock (gate)
            {
                Current(s);
                s.Width = (int)width; s.Height = (int)height;
                s.Busy = false;
                return new { id, sessionId = s.Token, width, height };
            }
        }
        catch (IOException) { throw Stale(); }
        finally
        {
            if (s.Width == 0) ReleaseAndStop(s);
        }
    }

    static byte[] Commands(JsonElement args, Session s)
    {
        bool resize = args.TryGetProperty("layout", out var layout);
        if (resize && !s.Extended) throw new InvalidDataException("Diese Sitzung unterstützt keinen Auflösungswechsel.");
        bool haveEvents = args.TryGetProperty("events", out var events);
        if (haveEvents && (events.ValueKind != JsonValueKind.Array || events.GetArrayLength() > 256))
            throw new InvalidDataException("Zu viele RDP-Eingaben.");
        int count = haveEvents ? events.GetArrayLength() : 0;
        var bytes = new byte[(count + (resize ? 2 : 1)) * 8]; // trailing zero record requests a frame
        if (resize) Layout(layout, bytes.AsSpan(count * 8), false);
        if (s.Extended && Api.B(args, "full")) bytes[^6] = 1;
        if (!haveEvents) return bytes;
        int offset = 0;
        foreach (var item in events.EnumerateArray())
        {
            if (item.ValueKind != JsonValueKind.Array || item.GetArrayLength() != 4)
                throw new InvalidDataException("Ungültiges RDP-Ereignis.");
            foreach (var part in item.EnumerateArray())
            {
                if (part.ValueKind != JsonValueKind.Number || !part.TryGetUInt16(out var value))
                    throw new InvalidDataException("Ungültige RDP-Eingabe.");
                BinaryPrimitives.WriteUInt16LittleEndian(bytes.AsSpan(offset), value);
                offset += 2;
            }
            int kind = item[0].GetInt32(), x = item[2].GetInt32(), y = item[3].GetInt32();
            if (kind is < 1 or > 3 || kind == 1 && (x >= s.Width || y >= s.Height)
                || kind != 1 && y != 0 || kind == 2 && x > 255)
                throw new InvalidDataException("Ungültige RDP-Eingabe.");
        }
        return bytes;
    }

    internal async Task<object> Io(JsonElement args)
    {
        Session s;
        byte[] events;
        lock (gate)
        {
            s = sessions.Values.FirstOrDefault(x => x.Token == Api.S(args, "sessionId")) ?? throw Stale();
            if (s.Busy) throw new InvalidOperationException("RDP-Anfrage läuft bereits.");
            events = Commands(args, s);
            s.Busy = true;
        }
        bool complete = false;
        byte[] pixels = [];
        try
        {
            await Task.Yield();
            using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(10));
            using var cancel = timeout.Token.Register(() => { lock (gate) Stop(s); });
            var worker = s.Worker!;
            await worker.StandardInput.BaseStream.WriteAsync(events);
            var output = worker.StandardOutput.BaseStream;
            var (kind, a, b) = await Header(output);
            if (kind == 5 && a == 8)
            {
                lock (gate) Current(s);
                return new { sessionId = s.Token, transportLost = true };
            }
            int x = 0, y = 0, patchWidth = 0, patchHeight = 0;
            if (kind == 6)
            {
                x = (int)(a & 0xffff); y = (int)(a >> 16);
                patchWidth = (int)(b & 0xffff); patchHeight = (int)(b >> 16);
                if (!s.Extended || !s.HasFrame || patchWidth == 0 || patchHeight == 0
                    || x + patchWidth > s.Width || y + patchHeight > s.Height)
                    throw new InvalidDataException("Ungültiger RDP-Bildausschnitt.");
            }
            else if (kind == 2) { patchWidth = (int)a; patchHeight = (int)b; }
            if (kind is 2 or 6)
            {
                pixels = new byte[checked(patchWidth * patchHeight * 4)];
                await output.ReadExactlyAsync(pixels);
            }
            else if (kind != 3) throw new InvalidDataException("Ungültige Antwort des RDP-Moduls.");
            lock (gate)
            {
                Current(s);
                if (kind == 2) { s.Width = (int)a; s.Height = (int)b; s.HasFrame = true; }
                s.Busy = false;
                complete = true;
                if (Api.B(args, "binary"))
                    return new BinaryFrame(s.Token, s.Width, s.Height, x, y, patchWidth, patchHeight, pixels);
                return new { sessionId = s.Token, width = s.Width, height = s.Height, x, y, patchWidth, patchHeight, pixels };
            }
        }
        catch (IOException) { throw Stale(); }
        finally
        {
            CryptographicOperations.ZeroMemory(events);
            if (!complete)
            {
                CryptographicOperations.ZeroMemory(pixels);
                ReleaseAndStop(s);
            }
        }
    }
}
