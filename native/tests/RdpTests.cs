using System.Diagnostics;
using System.Text;
using System.Text.Json;

namespace Organizer;

internal static class RdpTests
{
    static readonly string Pin = new('A', 64);
    const string Master = "RDP-test-master-passphrase";

    // Run in a separate process to exercise the exact anonymous pipe protocol and
    // blocked-reader cancellation on each OS without network access or real logins.
    internal static void Worker()
    {
        using var input = new BinaryReader(Console.OpenStandardInput());
        using var output = new BinaryWriter(Console.OpenStandardOutput());
        void Header(int kind, int a = 0, int b = 0)
        {
            output.Write(kind); output.Write(a); output.Write(b);
            output.Flush();
        }
        var firstLength = input.ReadInt32();
        if (OperatingSystem.IsWindows())
        {
            if (firstLength != 0x314C5243) return; // CRL1
            firstLength = input.ReadInt32();
        }
        bool extended = firstLength == 0x32504452;
        if (extended)
        {
            if (input.ReadUInt16() != 1280 || input.ReadUInt16() != 720 ||
                input.ReadUInt16() != 1 || input.ReadUInt16() != 1) return;
            firstLength = input.ReadInt32();
        }
        var fields = Enumerable.Range(0, 9)
            .Select(i => Encoding.UTF8.GetString(input.ReadBytes(i == 0 ? firstLength : input.ReadInt32()))).ToArray();
        if (fields[0].StartsWith("failure-", StringComparison.Ordinal))
        {
            Header(5, int.Parse(fields[0].Split('-', '.')[1]));
            return;
        }
        if (fields[0] == "desktop.example")
        {
            if (!fields.SequenceEqual(["desktop.example", "3389", @"DOMAIN\müller", "Test🔒", fields[4],
                "gateway.example", "4443", "gateway-user", "another-test-secret"]))
            {
                Header(5, 2);
                return;
            }
            if (fields[4] == "")
            {
                Header(4); output.Write(Encoding.ASCII.GetBytes(Pin));
                return;
            }
            if (fields[4] != Pin) { Header(5, 6); return; }
        }
        else if (fields[0] is "approval.example" or "denial.example")
        {
            if (!fields.Skip(1).SequenceEqual(["3389", "manual", "once", "",
                "gateway.example", "4443", "gateway-user", "another-test-secret"])) return;
            bool deny = fields[0] == "denial.example";
            File.WriteAllText(deny ? "awaiting-denial" : "awaiting-approval", "ok");
            if (!SpinWait.SpinUntil(() => File.Exists("decided"), TimeSpan.FromSeconds(75))) return;
            if (deny) { Header(5, 19); return; }
        }
        else if (fields[0] == "quick.example" && fields[4] == "")
        {
            Header(4); output.Write(Encoding.ASCII.GetBytes(Pin));
            return;
        }
        else if (fields[0] == "quick.example" && fields[4] == Pin) { }
        else if (!fields.Skip(1).SequenceEqual(["3389", "manual", "once", "", "", "0", "", ""]))
        {
            Header(5, 2);
            return;
        }
        if (fields[0] == "cancel-start.example") File.WriteAllText("unexpected-login", "failed");
        if (fields[0] == "cancel-auth.example")
        {
            File.WriteAllText("waiting-for-eof", "ok");
            if (input.BaseStream.ReadByte() == -1)
                File.WriteAllText("login-cancelled", "ok");
            return;
        }
        if (fields[0] == "hang.example")
        {
            File.WriteAllText("connecting", "ok");
            Thread.Sleep(TimeSpan.FromSeconds(20));
            return;
        }
        Header(1, 2, 1);
        if (fields[0] == "keys.example")
        {
            // Read two distinct RPC batches from the pipe. Each frame marker
            // must follow its final key-up, even with full-frame polling.
            foreach (ushort[] expected in new ushort[][]
            {
                [2, 0x100, 0x5b, 0, 2, 0, 0x13, 0, 2, 0x8000, 0x13, 0, 2, 0x8100, 0x5b, 0, 0, 1, 0, 0],
                [2, 0, 1, 0, 2, 0x8000, 1, 0, 0, 1, 0, 0]
            })
            {
                foreach (ushort value in expected)
                    if (input.ReadUInt16() != value) return;
                Header(3);
            }
        }
        bool frame = true;
        while (true)
        {
            ushort kind;
            try { kind = input.ReadUInt16(); }
            catch (EndOfStreamException) { return; }
            var flags = input.ReadUInt16();
            var a = input.ReadUInt16();
            var b = input.ReadUInt16();
            if (kind == 4)
            {
                if (fields[0] == "failed.example") Environment.ExitCode = 1;
                if (fields[0] == "stuck.example") Thread.Sleep(TimeSpan.FromSeconds(20));
                if (fields[0] == "slow.example")
                {
                    File.WriteAllText("closing", "ok");
                    if (!SpinWait.SpinUntil(() => File.Exists("release"), TimeSpan.FromSeconds(8))) return;
                }
                if (fields[0] is "slow.example" or "drawing.example" or "shutdown.example")
                    File.WriteAllText(fields[0] + ".closed", "ok");
                return;
            }
            if (kind is 1 or 2 or 3)
            {
                if ((kind, flags, a, b) is not ((1, 2048, 1, 0) or (2, 32768, 42, 0) or (3, 0, 252, 0))) return;
                continue;
            }
            if (kind == 5 && extended && flags == 1 && a == 1024 && b == 768) continue;
            if (kind != 0 || a + b != 0 || flags != 0 && !(extended && flags == 1)) return;
            if (extended && !frame && flags == 0)
            {
                if (fields[0] == "three.example") { Header(5, 8); return; }
                Header(6, fields[0] == "two.example" ? 2 : 1, (1 << 16) | 1);
                output.Write(new byte[] { 10, 0, 255, 255 }); output.Flush();
                continue;
            }
            if (flags == 1) frame = true;
            if (fields[0] == "drawing.example")
            {
                Header(2, 512, 512);
                File.WriteAllText("drawing", "ok");
                if (!SpinWait.SpinUntil(() => File.Exists("draw"), TimeSpan.FromSeconds(8))) return;
                output.Write(new byte[512 * 512 * 4]);
                output.Flush();
                continue;
            }
            if (fields[0] == "big.example") { Header(2, 4000, 2000); return; }
            if (fields[0] == "disconnect.example") return;
            if (!frame) { Header(3); continue; }
            Header(2, 2, 1);
            output.Write(new byte[] { 1, 2, 3, 4, 5, 6, 7, 8 }); output.Flush();
            frame = false;
        }
    }

    internal static async Task Run(bool slowLogin = false)
    {
        var root = Directory.CreateTempSubdirectory("itop-rdp-").FullName;
        var made = 0;
        using var releaseStart = new ManualResetEventSlim(true);
        var starting = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        ProcessStartInfo WorkerStart()
        {
            Interlocked.Increment(ref made);
            if (!releaseStart.IsSet)
            {
                starting.TrySetResult();
                if (!releaseStart.Wait(TimeSpan.FromSeconds(10))) throw new TimeoutException("Test launch gate");
            }
            var app = "Organizer.Tests" + (OperatingSystem.IsWindows() ? ".exe" : "");
            var start = new ProcessStartInfo(Path.Combine(AppContext.BaseDirectory, app)) { WorkingDirectory = root };
            start.ArgumentList.Add("--rdp-test-worker");
            ProtocolTests.UseTestRuntime(start);
            return start;
        }
        static void Check(bool value, string name)
        {
            if (!value) throw new Exception("RDP: " + name);
            Console.WriteLine("PASS RDP " + name);
        }
        static async Task Reject(Task<JsonElement> call, string name)
        {
            try { await call.WaitAsync(TimeSpan.FromSeconds(5)); }
            catch (Exception ex) when (ex is InvalidDataException or InvalidOperationException or OperationCanceledException)
            { Check(true, name); return; }
            throw new Exception("RDP accepted invalid request: " + name);
        }
        try
        {
            using var workspace = new Workspace(Path.Combine(root, "vault"), WorkerStart);
            using var broker = new Broker(workspace);
            var api = new Api(workspace) { Broker = broker };
            async Task<JsonElement> Call(string method, object args) => JsonSerializer.SerializeToElement(
                await api.Call(method, JsonSerializer.SerializeToElement(args, Json.Options)), Json.Options);
            Task<JsonElement> Open(string id) => Call("rdp-open", new { id, username = "manual", password = "once" });
            Task<JsonElement> Io(string sessionId) => Call("rdp-io", new { sessionId });
            Task<JsonElement> Close(string sessionId) => Call("rdp-close", new { sessionId });
            string Marker(string name) => Path.Combine(root, name);
            async Task WaitForMarker(string name)
            {
                for (int i = 0; i < 250 && !File.Exists(Marker(name)); ++i) await Task.Delay(20);
                Check(File.Exists(Marker(name)), $"worker reached {name}");
            }
            static string Token(JsonElement reply) => reply.GetProperty("sessionId").GetString()!;
            var target = new Server { Id = "desktop", Name = "Target", Host = "desktop.example", Protocol = "RDP", User = "fallback" };
            var gateway = new Server { Id = "gateway", Name = "Gateway", Host = "gateway.example", Protocol = "HTTPS", Port = 4443, Role = "RD-Gateway" };
            workspace.Unlock(Master, true);
            workspace.Change(d =>
            {
                d.Servers.AddRange([target, gateway]);
                foreach (var name in new[] { "approval", "denial", "cancel-start", "cancel-auth", "hang", "big", "disconnect", "slow", "drawing", "shutdown", "stuck", "failed",
                    "one", "two", "three", "four", "five", "six", "seven", "keys" })
                    d.Servers.Add(new() { Id = name, Name = name, Host = name + ".example", Protocol = "RDP" });
                foreach (var code in new[] { 2, 19, 20, 21, 999 })
                    d.Servers.Add(new() { Id = $"probe-{code}", Name = "Private name", Host = $"failure-{code}.example", Protocol = "RDP" });
                d.Credentials.Add(new() { Id = "login", ServerId = target.Id, Name = "RDP login", Username = @"DOMAIN\müller", Secret = "Test🔒" });
                d.Credentials.Add(new() { Id = "gw-login", ServerId = gateway.Id, Name = "Gateway login", Username = "gateway-user", Secret = "another-test-secret" });
                return true;
            });
            var profile = new { id = "desktop", credentialId = "login", gatewayId = "gateway", gatewayCredentialId = "gw-login",
                host = target.Host, port = target.Port, gatewayHost = gateway.Host, gatewayPort = gateway.Port };
            Task<JsonElement> Confirm(string fingerprint) => Call("save-rdp-profile", new
            {
                profile.id, profile.credentialId, profile.gatewayId, profile.gatewayCredentialId, fingerprint, confirmed = true,
            });
            var snapshot = await Call("snapshot", new { });
            Check(snapshot.GetProperty("rdpAvailable").GetBoolean(), "worker available");
            await Reject(Call("save-rdp-profile", new { id = "desktop", credentialId = "gw-login" }), "target password belongs to target");
            await Reject(Call("save-rdp-profile", new { id = "desktop", gatewayId = "gateway", gatewayCredentialId = "login" }), "separate gateway password");
            await Reject(Call("save-rdp-profile", new { id = "desktop", fingerprint = "abc" }), "invalid certificate");
            await Reject(Call("save-rdp-profile", new { profile.id, profile.credentialId, host = "stale.example" }), "stale target in profile");
            await Reject(Call("save-rdp-profile", new { profile.id, profile.gatewayId, profile.gatewayCredentialId, gatewayPort = 443 }), "stale gateway in profile");
            await Reject(Call("rdp-open", new { id = "one", username = "manual", password = "once", port = 9999 }), "stale target in connection");
            await Reject(Open("gateway"), "HTTPS gateway cannot be opened as an RDP target");
            await Reject(Call("rdp-open", new { id = "one", username = "user", password = new string('ä', 32769) }), "UTF-8 byte limit");
            Check(made == 0, "invalid requests spawn no process");
            foreach (var (code, endpoint, cause) in new[]
            {
                (5, "RD-Gateway", "nicht vertrauenswürdig"), (6, "RDP", "Fingerabdruck"),
                (9, "RDP-Server", "nicht vertrauenswürdig"),
                (10, "RDP-Server", "widerrufen"), (11, "RD-Gateway", "widerrufen"),
                (12, "RDP-Server", "Sperrliste"), (13, "RD-Gateway", "Sperrliste"),
                (14, "RDP-Server", "abgelaufen"), (15, "RD-Gateway", "abgelaufen"),
                (16, "RDP-Server", "Name"), (17, "RD-Gateway", "Name"),
                (18, "RDP-Server", "Anzeigetreiber"), (19, "RD-Gateway", "verweigert"),
                (20, "RD-Gateway", "NPS"), (21, "RD-Gateway", "Erreichbarkeit")
            })
            {
                int before = made;
                try
                {
                    await Call("rdp-open", new { id = "quick-rdp-99", quick = true,
                        host = $"failure-{code}.example", port = 3389, username = "manual", password = "once" });
                    throw new Exception($"Failure {code} must not create a session or offer an override");
                }
                catch (InvalidOperationException ex) when (ex.Message.Contains(endpoint) && ex.Message.Contains(cause))
                {
                    Check(made == before + 1, $"terminal error {code} identifies {endpoint} and {cause}");
                }
            }
            foreach (var (code, viaGateway) in new[] { (2, false), (2, true), (19, true), (20, true), (21, true), (999, true) })
            {
                string id = $"probe-{code}";
                if (viaGateway)
                    await Call("save-rdp-profile", new { id, profile.gatewayId, profile.gatewayCredentialId });
                int before = made;
                try
                {
                    await Open(id);
                    throw new Exception("RDP diagnosis must never open a desktop");
                }
                catch (RdpSessions.ConnectionFailure ex)
                {
                    Check(made == before + 1, $"RDP failure {code} cannot trigger an implicit retry");
                    if (code == 999)
                    {
                        Check(ex.Details is null, "unknown worker data is not exported");
                        continue;
                    }
                    Check(Json.Write(ex.Details) == Json.Write(new { code, viaGateway }),
                        $"diagnosis {code} contains only the code and resolved route");
                    Check(ex.Message.Contains("RD-Gateway") == viaGateway &&
                        !new[] { id, "Private name", ".example", "gateway-user", "another-test-secret", "manual", "once", "Duo" }
                            .Any(ex.Message.Contains), $"message {code} omits private data and assumptions about the provider");
                }
            }
            var layout = new { width = 1280, height = 720, monitors = 1, dynamic = true };
            var quick = new { id = "quick-rdp-1", host = "quick.example", port = 3389,
                username = "manual", password = "once", quick = true, layout };
            await Reject(Call("rdp-open", new { quick.id, quick.host, quick.port, quick.password, quick.username,
                quick = true, credentialId = "login" }), "quick login cannot read saved credentials");
            await Reject(Call("rdp-open", new { id = "one", username = "manual", password = "once",
                layout = new { width = 4096, height = 2048, monitors = 2 } }), "layout bound before login");
            await Reject(Call("rdp-open", new { id = "one", credentialId = "login" }), "one-off account scope");
            Check((await Call("rdp-open", quick)).GetProperty("certificate").GetString() == Pin, "quick challenge");
            await Reject(Call("rdp-open", new { quick.id, host = "other.example", quick.port, quick.password,
                quick.username, quick = true, confirmed = true, fingerprint = Pin }), "quick challenge binds endpoint");
            var quickToken = Token(await Call("rdp-open", new { quick.id, quick.host, quick.port,
                quick.password, quick.username, quick = true, confirmed = true, fingerprint = Pin, layout }));
            Check(!workspace.Clone().Servers.Any(s => s.Host == quick.host), "quick target not saved");
            await Call("rdp-close", new { sessionId = quickToken });
            await Reject(Call("rdp-open", new { quick.id, quick.host, quick.port, quick.password, quick.username,
                quick = true, confirmed = true, fingerprint = Pin }), "temporary pin expires on disconnect");
            async Task<string> Extended(string id) => Token(await Call("rdp-open",
                new { id, username = "manual", password = "once", layout }));
            var keys = await Extended("keys");
            await Call("rdp-io", new { sessionId = keys, full = true, events = new int[][]
                { [2, 256, 91, 0], [2, 0, 19, 0], [2, 32768, 19, 0], [2, 33024, 91, 0] } });
            await Call("rdp-io", new { sessionId = keys, full = true, events = new int[][]
                { [2, 0, 1, 0], [2, 32768, 1, 0] } });
            await Close(keys);
            var first = await Extended("one");
            var full = await Io(first);
            Check(full.GetProperty("patchWidth").GetInt32() == 2, "initial full frame");
            var body = await api.Call("rdp-io", JsonSerializer.SerializeToElement(new { sessionId = first,
                binary = true, layout = new { width = 1024, height = 768, monitors = 1 } }));
            Check(body is RdpSessions.BinaryFrame { X: 1, Y: 0, PatchWidth: 1, PatchHeight: 1,
                Width: 2, Height: 1, Pixels: [10, 0, 255, 255] } && !Json.Write(body).Contains("pixels"),
                "resize control and raw unencoded pixel patch");
            var reset = await Call("rdp-io", new { sessionId = first, full = true });
            Check(reset.GetProperty("patchWidth").GetInt32() == 2, "full refresh for opt-in recording");
            await Call("rdp-close", new { sessionId = first });
            var second = await Extended("two");
            await Io(second);
            await Reject(Io(second), "reject patch beyond desktop");
            var third = await Extended("three");
            await Io(third);
            int beforeRetry = made;
            Check((await Io(third)).GetProperty("transportLost").GetBoolean() && beforeRetry == made,
                "network failure never retries in backend");
            await Reject(Io(third), "transport failure invalidates token");
            await Call("save-rdp-profile", profile);
            await Reject(Confirm(Pin), "unseen certificate challenge");
            var challenge = await Call("rdp-open", new { id = "desktop" });
            Check(challenge.GetProperty("certificate").GetString() == Pin && !challenge.TryGetProperty("sessionId", out _), "certificate challenge");
            await Reject(Confirm(new string('F', 64)), "different fingerprint");
            await Confirm(Pin);
            await Reject(Confirm(Pin), "single use challenge");
            workspace.Lock();
            workspace.Unlock(Master, false);
            var server = workspace.Clone().Servers[0];
            Check(server.Rdp?.Fingerprint == Pin && !File.ReadAllText(workspace.FilePath).Contains(Pin), "profile survives encrypted reopen");
            var sessionId = Token(await Call("rdp-open", new { profile.id, profile.host, profile.port }));
            await Reject(Open("desktop"), "single session per target");
            await Reject(Call("rdp-io", new { sessionId, events = new int[][] { [4, 0, 0, 0] } }), "cannot inject a close");
            await Reject(Call("rdp-io", new { sessionId, events = Enumerable.Repeat(new[] { 2, 0, 1, 0 }, 257) }), "input batch bound");
            var frame = await Call("rdp-io", new { sessionId, events = new int[][] { [1, 2048, 1, 0], [2, 32768, 42, 0], [3, 0, 252, 0] } });
            Check(frame.GetProperty("pixels").GetString() == "AQIDBAUGBwg=" && (await Io(sessionId)).GetProperty("pixels").GetString() == "",
                "keyboard, mouse, unicode, RGBA and unchanged frame");
            gateway.Host = "other.example";
            await Call("save-server", new { server = gateway });
            Check(workspace.Clone().Servers[0].Rdp is null, "gateway substitution unbinds the profile");
            await Reject(Io(sessionId), "gateway edit closes the desktop");
            await Call("save-server", new { server });
            Check(workspace.Clone().Servers[0].Rdp is null, "generic server edits cannot reinstall a stale profile");
            await Reject(Io(Token(await Open("big"))), "oversized worker frame");
            await Reject(Io(Token(await Open("disconnect"))), "worker disconnect");

            var otherTab = Token(await Open("one"));
            releaseStart.Reset();
            var coldStart = Open("cancel-start");
            try
            {
                await starting.Task.WaitAsync(TimeSpan.FromSeconds(5));
                var cancel = Task.Run(() => Call("rdp-close", new { id = "cancel-start" }));
                Check((await cancel.WaitAsync(TimeSpan.FromSeconds(3))).GetBoolean(),
                    "a slow process launch does not block cancellation");
                await Io(otherTab).WaitAsync(TimeSpan.FromSeconds(3));
                Check(!coldStart.IsCompleted, "another tab works while the launcher is blocked");
            }
            finally { releaseStart.Set(); }
            await Reject(coldStart, "cancelled cold launch cannot return a session");
            Check(!File.Exists(Marker("unexpected-login")), "a revoked worker never receives credentials");

            gateway.Host = "gateway.example";
            await Call("save-server", new { server = gateway });
            foreach (string id in new[] { "approval", "denial" })
                await Call("save-rdp-profile", new { id, profile.gatewayId, profile.gatewayCredentialId });
            int beforeDecisions = made;
            var waiting = Open("approval");
            var denied = Open("denial");
            await WaitForMarker("awaiting-approval");
            await WaitForMarker("awaiting-denial");
            if (slowLogin) await Task.Delay(TimeSpan.FromSeconds(46));
            await Io(otherTab);
            Check(!waiting.IsCompleted && !denied.IsCompleted, "pending gateway sign-ins do not block other tabs");
            await Reject(Open("approval"), "a pending approval cannot start a second login");
            File.WriteAllText(Marker("decided"), "ok");
            try
            {
                await denied.WaitAsync(TimeSpan.FromSeconds(5));
                throw new Exception("Delayed gateway denial opened a session");
            }
            catch (InvalidOperationException ex) when (ex.Message.Contains("verweigert"))
            {
                Check(made == beforeDecisions + 2, "delayed gateway denial does not retry or bypass MFA");
            }
            var approved = Token(await waiting.WaitAsync(TimeSpan.FromSeconds(5)));
            await Io(approved);
            Check((await Close(approved)).GetBoolean(), slowLogin
                ? "gateway approval after 46 seconds reaches the first frame"
                : "delayed approval reaches the first frame");
            await Close(otherTab);

            var slow = Token(await Open("slow"));
            await Io(slow);
            var slowClose = Close(slow);
            await WaitForMarker("closing");
            var beforeReopen = made;
            var reopening = Open("slow");
            await Task.Delay(450); // deliberately longer than the old forced-kill deadline
            Check(!slowClose.IsCompleted && !reopening.IsCompleted && made == beforeReopen,
                "reconnect waits for the previous worker without a second login");
            await Reject(Io(slow), "old token revoked while transport drains");
            File.WriteAllText(Marker("release"), "ok");
            Check((await slowClose).GetBoolean() && File.Exists(Marker("slow.example.closed")),
                "close replies after the worker completed its disconnect");
            var reopened = Token(await reopening);
            Check(reopened != slow && !(await Close(slow)).GetBoolean(), "old close cannot terminate the new session");
            await Io(reopened);
            await Close(reopened);

            var drawing = Token(await Open("drawing"));
            var pendingFrame = Io(drawing);
            await WaitForMarker("drawing");
            var pendingClose = Close(drawing);
            Check(!pendingClose.IsCompleted, "closing waits for the in-flight frame reader");
            File.WriteAllText(Marker("draw"), "ok");
            await Reject(pendingFrame, "closed tab discards the in-flight image");
            Check((await pendingClose).GetBoolean() && File.Exists(Marker("drawing.example.closed")),
                "frame larger than the pipe drains before graceful close");

            var stuck = Token(await Open("stuck"));
            var timeoutClose = Close(stuck);
            var queued = Open("stuck");
            var other = Token(await Open("shutdown"));
            await Io(other);
            Check(!timeoutClose.IsCompleted, "unrelated tab remains usable during disconnect");
            await Reject(timeoutClose, "unresponsive worker has a bounded fallback and reports failed disconnect");
            await Reject(queued, "queued reconnect stops after failed disconnect");
            await Reject(Close(Token(await Open("failed"))), "worker exit failure is reported");
            workspace.Lock();
            await Reject(Io(other), "lock invalidates session before waiting for shutdown");
            await workspace.Rdp.Drain().WaitAsync(TimeSpan.FromSeconds(5));
            Check(File.Exists(Marker("shutdown.example.closed")), "shutdown drains active and already closing workers");
            workspace.Unlock(Master, false);

            var open = await Task.WhenAll(new[] { "one", "two", "three", "four", "five", "six" }.Select(Open));
            await Reject(Open("seven"), "six concurrent sessions");
            Check((await Call("rdp-close", new { id = "one" })).GetBoolean(), "close by server after connect");
            await Reject(Io(Token(open[0])), "closed session");
            await Call("archive-server", new { id = "two" });
            await Reject(Io(Token(open[1])), "archiving invalidates an active target");
            var interrupted = Open("cancel-auth");
            await WaitForMarker("waiting-for-eof");
            Check((await Call("rdp-close", new { id = "cancel-auth" })).GetBoolean(), "close waits for interrupted login");
            Check(File.Exists(Marker("login-cancelled")), "worker receives EOF and can finish gateway shutdown during login");
            await Reject(interrupted, "interrupted login cannot publish a session");
            var opening = Open("hang");
            for (int i = 0; i < 250 && !File.Exists(Path.Combine(root, "connecting")); i++) await Task.Delay(20);
            Check(File.Exists(Path.Combine(root, "connecting")), "worker is blocked connecting");
            workspace.Lock();
            await Reject(opening, "locking interrupts a blocked connection");
            await workspace.Rdp.Drain().WaitAsync(TimeSpan.FromSeconds(5));
            workspace.Unlock(Master, false);
            await Reject(Io(Token(open[2])), "unlock does not revive other desktops");
        }
        finally { Directory.Delete(root, true); }
    }
}
