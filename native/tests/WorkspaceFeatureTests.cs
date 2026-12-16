using System.Security.Cryptography;
using System.Text.Json;

namespace Organizer;

public static class WorkspaceFeatureTests
{
    public static async Task Run()
    {
        var root = Path.Combine(
            Path.GetTempPath(),
            "itop-workspace-features-" + Guid.NewGuid().ToString("N")
        );
        Directory.CreateDirectory(root);
        var checks = 0;
        void Check(bool value, string text)
        {
            if (!value)
                throw new Exception("FAILED: " + text);
            checks++;
            Console.WriteLine("PASS " + text);
        }
        async Task Reject(Func<Task<object?>> action, string text)
        {
            try
            {
                await action();
            }
            catch
            {
                Check(true, text);
                return;
            }
            throw new Exception("FAILED: " + text);
        }
        try
        {
            using var workspace = new Workspace(Path.Combine(root, "vault"));
            using var broker = new Broker(workspace);
            var api = new Api(workspace) { Broker = broker };
            workspace.Locked = () =>
            {
                broker.RevokeAll();
                api.ClearPreviews();
            };
            Task<object?> Call(string method, object args) =>
                api.Call(method, JsonSerializer.SerializeToElement(args, Json.Options));
            await Reject(
                () => Call("generate-password", new { }),
                "generator requires unlocked workspace"
            );
            workspace.Unlock("feature-master-passphrase", true);
            var generated = JsonSerializer.SerializeToElement(
                await Call("generate-password", new { requestId = 42 }),
                Json.Options
            );
            var password = generated.GetProperty("password").GetString()!;
            Check(
                password.Length == 24
                    && generated.GetProperty("requestId").GetInt32() == 42
                    && password.Any(char.IsLower)
                    && password.Any(char.IsUpper)
                    && password.Any(char.IsDigit),
                "generator defaults and request binding"
            );
            Check(
                workspace.Clone().Credentials.Count == 0
                    && !File.ReadAllText(workspace.FilePath).Contains(password),
                "generation does not save a credential"
            );
            var digits = JsonSerializer
                .SerializeToElement(
                    await Call(
                        "generate-password",
                        new
                        {
                            length = 64,
                            lower = false,
                            upper = false,
                            symbols = false,
                        }
                    ),
                    Json.Options
                )
                .GetProperty("password")
                .GetString()!;
            Check(
                digits.Length == 64 && digits.All(char.IsAsciiDigit),
                "generator honors character groups and length"
            );
            var vnc = JsonSerializer
                .SerializeToElement(
                    await Call("generate-password", new { vnc = true, length = 100 }),
                    Json.Options
                )
                .GetProperty("password")
                .GetString()!;
            Check(
                vnc.Length == 8 && vnc.All(char.IsAsciiLetterOrDigit),
                "VNC generator uses eight ASCII characters"
            );
            await Reject(
                () =>
                    Call(
                        "generate-password",
                        new
                        {
                            lower = false,
                            upper = false,
                            digits = false,
                            symbols = false,
                        }
                    ),
                "generator rejects empty alphabet"
            );
            await Reject(
                () => Call("generate-password", new { length = 10000 }),
                "generator bounds password length"
            );
            const string clientUrl = "https://desktop.example.org/guacamole/#/client/MQBjAG15c3Fs";
            bool Accepted(string url)
            {
                var server = new Server { Name = "URL test", Host = "192.0.2.19", GuacamoleUrl = url };
                try { Validation.Check(new WorkspaceData { Servers = [server] }); return true; }
                catch (InvalidDataException) { return false; }
            }
            string[] valid = [
                "", clientUrl, "https://desktop.example.org/guacamole/", "https://example.org",
                "https://desktop.example.org:8443/access/guac/#/", "http://localhost:8080/guacamole/",
                "http://127.0.0.1:8088/guacamole/", "http://[::1]:8080/#/client/MQBhAGQ=",
            ];
            Check(valid.All(Accepted), "Guacamole accepts optional portals, the dashboard and client links");
            string[] invalid = [
                "http://example.org", "http://localhost.evil.test/", "http://127.1/", "http://2130706433/",
                "http://127.0.0.2/", "http://[::ffff:127.0.0.1]/", "http://[0:0:0:0:0:0:0:1]/",
                "https://@example.org/", "https://user:pass@example.org/", "https://example.org:0/",
                "https://example.org:65536/", "https://example.org/#/settings", "https://example.org/#/client/",
                "https://example.org/?token=test", "https://example.org/#/client/test?token=x", clientUrl + "&token=x",
                "https://example.org/a/../b", "https://example.org/%0A", "https://example.org/#/client/../other",
                "javascript:alert(1)", "file:///tmp/desktop", "//example.org/", "https:\\example.org",
                "https://example.org/\n", "https://exam\tple.org/", clientUrl + new string('A', 4096),
            ];
            Check(!invalid.Any(Accepted), "Guacamole rejects nonlocal HTTP, credentials, parameters and invalid routes");
            var rdp = new { name = "RDP", host = "192.0.2.21", protocol = "RDP" };
            var rdpId = (string)(await Call("save-server", new { server = rdp }))!;
            Server Rdp() => workspace.Clone().Servers.Single(s => s.Id == rdpId);
            Check(Rdp().Port == 3389 && !Json.Write(Rdp()).Contains("guacamoleUrl"),
                "RDP defaults to 3389 without adding an empty URL to existing data");
            await Call("save-server", new { server = new { id = rdpId, rdp.name, rdp.host, rdp.protocol, port = 22, guacamoleUrl = clientUrl } });
            await Call("save-server", new { server = new { id = rdpId, rdp.name, rdp.host, rdp.protocol, guacamoleUrl = "" } });
            Check(Rdp().Port == 22 && Rdp().GuacamoleUrl is null,
                "clearing the optional portal preserves an explicit RDP port when the edit omits it");
            TabLabel[] Labels(object? result = null) =>
                JsonSerializer.SerializeToElement(result ?? workspace.Snapshot(), Json.Options)
                    .GetProperty("tabLabels").Deserialize<TabLabel[]>(Json.Options)!;
            var tab = new { contextId = "local", id = rdpId, protocol = "RDP", slot = 1, alias = "Desktop-private", group = "Büro" };
            Check(Labels().Length == 0 && !Json.Write(workspace.Clone()).Contains("tabLabels"),
                "an untouched vault has no tab preferences or added storage fields");
            var beforeEdit = workspace.CatalogRevision;
            var saved = await Call("save-tab-label", tab);
            var labelRevision = JsonSerializer.SerializeToElement(saved, Json.Options).GetProperty("tabLabelsRevision").GetInt64();
            Check(labelRevision > beforeEdit && labelRevision == JsonSerializer.SerializeToElement(workspace.Snapshot(), Json.Options)
                .GetProperty("tabLabelsRevision").GetInt64(), "label revisions identify snapshots from before the save");
            var first = Labels(saved).Single();
            Check(first == new TabLabel(rdpId, tab.protocol, 1, tab.alias, tab.group) && Rdp().Name == rdp.name,
                "save returns a private label without modifying the server");
            await Call("save-tab-label", tab with { protocol = "SSH", alias = "Logs", group = "" });
            await Call("save-tab-label", tab with { protocol = "SSH", slot = 2, alias = "", group = "Wartung" });
            await Call("save-tab-label", tab with { protocol = "SSH", alias = "Shell", group = "" });
            Check(Labels().Length == 3 && Labels().Contains(first)
                && Labels().Contains(new TabLabel(rdpId, "SSH", 1, "Shell", ""))
                && Labels().Contains(new TabLabel(rdpId, "SSH", 2, "", "Wartung")),
                "renaming one parallel slot leaves other slots and protocols intact");
            var encrypted = File.ReadAllBytes(workspace.FilePath);
            await Reject(() => Call("save-tab-label", tab with { contextId = "" }), "tab edit requires a context");
            await Reject(() => Call("save-tab-label", tab with { contextId = "other" }), "tab edit rejects a stale context");
            await Reject(() => Call("save-tab-label", tab with { id = "quick" }), "unsaved targets cannot retain labels");
            await Reject(() => Call("save-tab-label", tab with { protocol = "other" }), "tab protocol must be supported");
            await Reject(() => Call("save-tab-label", tab with { slot = 0 }), "tab slots are one-based");
            await Reject(() => Call("save-tab-label", tab with { slot = 257 }), "tab slots have an upper bound");
            await Reject(() => Call("save-tab-label", tab with { alias = new string('a', 49) }), "tab name length is bounded");
            await Reject(() => Call("save-tab-label", tab with { group = new string('g', 33) }), "tab group length is bounded");
            await Reject(() => Call("save-tab-label", tab with { alias = "Bad\u202ename" }), "tab names reject direction overrides");
            await Reject(() => Call("save-tab-label", tab with { group = "Bad\nname" }), "tab groups reject control characters");
            await Reject(() => Call("save-tab-label", new { tab.id, tab.contextId, tab.protocol, tab.slot, alias = "" }),
                "omitted fields cannot silently wipe tab preferences");
            Check(File.ReadAllBytes(workspace.FilePath).SequenceEqual(encrypted) && !File.ReadAllText(workspace.FilePath).Contains(tab.alias),
                "rejected label changes leave the encrypted vault unchanged");
            await Call("archive-server", new { id = rdpId });
            Check(Labels().Length == 0, "archiving a server hides its labels");
            await Reject(() => Call("save-tab-label", tab), "archived servers cannot receive labels");
            await Call("archive-server", new { id = rdpId });
            Check(Labels().Length == 3, "restoring an archived server restores its labels");
            await Call("save-tab-label", tab with { protocol = "SSH", alias = "", group = "" });
            await Call("save-tab-label", tab with { protocol = "SSH", slot = 2, alias = "", group = "" });
            var target = new Server
            {
                Name = "Desktop",
                Host = "192.0.2.20",
                Protocol = "HTTPS",
                GuacamoleUrl = clientUrl,
            };
            var gateway = new Server
            {
                Name = "Gateway",
                Host = "192.0.2.10",
                User = "admin",
            };
            await Call("save-server", new { server = target });
            await Call("save-server", new { server = gateway });
            await Reject(() => Call("save-server", new { server = new { target.Id, target.Name, target.Host, guacamoleUrl = "http://external.example.org/" } }),
                "an invalid Guacamole edit is rejected before persistence");
            workspace.Lock();
            await Reject(() => Call("save-tab-label", tab), "locked vault rejects tab edits");
            workspace.Unlock("feature-master-passphrase", false);
            Check(Labels().Single() == first, "labels and individual resets survive an encrypted reopen");
            Check(workspace.Clone().Servers.Single(s => s.Id == target.Id).GuacamoleUrl == clientUrl
                && !File.ReadAllText(workspace.FilePath).Contains("desktop.example.org"),
                "the validated Guacamole link survives encrypted reopen");
            var credential = new Credential
            {
                Name = "VNC",
                ServerId = target.Id,
                Secret = "vnc-pass",
            };
            await Call("save-credential", new { credential });
            var profile = new VncProfile
            {
                Host = "192.0.2.20",
                GatewayId = gateway.Id,
                CredentialId = credential.Id,
            };
            await Call("save-vnc-profile", new { id = target.Id, profile });
            Check(
                workspace.Clone().Servers.Single(s => s.Id == target.Id).Vnc?.GatewayId
                    == gateway.Id,
                "VNC profile retains gateway and credential references"
            );
            Check(
                !Json.Write(workspace.Snapshot()).Contains("vnc-pass"),
                "VNC credential remains absent from ordinary snapshot"
            );
            await Reject(
                () =>
                    Call(
                        "save-vnc-profile",
                        new { id = target.Id, profile = new VncProfile { GatewayId = "missing" } }
                    ),
                "VNC rejects missing gateways"
            );
            await Reject(
                () =>
                    Call(
                        "save-vnc-profile",
                        new
                        {
                            id = gateway.Id,
                            profile = new VncProfile { CredentialId = credential.Id },
                        }
                    ),
                "VNC rejects another server's credential"
            );
            await Call("generate-key", new { name = "Association key" });
            var key = workspace.Clone().Keys.Single();
            await Call("assign-key", new { keyId = key.Id, serverId = gateway.Id });
            Check(
                workspace.Clone().Servers.Single(s => s.Id == gateway.Id).KeyId == key.Id,
                "key assignment from key view persists"
            );
            await Call(
                "assign-key",
                new
                {
                    keyId = key.Id,
                    serverId = gateway.Id,
                    remove = true,
                }
            );
            Check(
                workspace.Clone().Servers.Single(s => s.Id == gateway.Id).KeyId == "",
                "removing a key association retains key material"
            );
            var package = Path.Combine(root, "desktop.itserver");
            await Call(
                "export-server",
                new
                {
                    id = target.Id,
                    path = package,
                    password = "package-passphrase",
                    @private = true,
                }
            );
            var preview = JsonSerializer.SerializeToElement(
                await Call(
                    "preview-import",
                    new { path = package, password = "package-passphrase" }
                ),
                Json.Options
            );
            await Call(
                "apply-import",
                new
                {
                    id = preview.GetProperty("id").GetString(),
                    mode = "copy",
                    confirmed = true,
                }
            );
            var copy = workspace.Clone().Servers.Single(s => s.Name == "Desktop (2)");
            Check(copy.GuacamoleUrl == clientUrl, "encrypted server-package import preserves a Guacamole link");
            Check(
                copy.Vnc?.GatewayId == "unresolved",
                "single-server import requires external gateway reselection"
            );
            Check(
                workspace
                    .Clone()
                    .Credentials.Any(c =>
                        c.Id == copy.Vnc?.CredentialId
                        && c.ServerId == copy.Id
                        && c.Secret == "vnc-pass"
                    ),
                "server import remaps saved VNC credential atomically"
            );
            var backup = Path.Combine(root, "all.itbackup");
            await Call("backup", new { path = backup, password = "backup-passphrase" });
            var backupEnvelope = CryptoStore.Read(backup);
            var backupKey = CryptoStore.Derive("backup-passphrase", backupEnvelope.Salt);
            var restored = CryptoStore.Decrypt(backupEnvelope, backupKey);
            CryptographicOperations.ZeroMemory(backupKey);
            Check(restored.Settings.TabLabels is null && Labels().Single() == first,
                "portable backups omit device-local tab labels without removing them");
            await Call("save-tab-label", tab with { alias = "", group = "" });
            Check(Labels().Length == 0 && workspace.Clone().Settings.TabLabels is null,
                "clearing the last label removes its optional storage field");
            var unicode = string.Concat(Enumerable.Repeat("🖥", 48));
            await Call("save-tab-label", tab with { alias = unicode });
            Check(Labels().Single().Alias == unicode, "Unicode scalar values have the same limits as the editor");
            workspace.Change(d => d.Servers.RemoveAll(s => s.Id == rdpId));
            Check(workspace.Clone().Settings.TabLabels is null, "permanent server removal prunes orphaned preferences");
            Check(restored.Servers.Single(s => s.Id == target.Id).GuacamoleUrl == clientUrl,
                "complete backup preserves a Guacamole link");
            Check(
                restored.Servers.Single(s => s.Id == target.Id).Vnc?.GatewayId == gateway.Id,
                "complete backup preserves gateway references"
            );
            await Call("save-template", new { id = target.Id, name = "Template" });
            Check(workspace.Clone().Templates.Single().GuacamoleUrl is null, "templates exclude Guacamole links");
            Check(
                workspace.Clone().Templates.Single().Vnc is null,
                "templates exclude VNC identities and credential references"
            );
            // Create an actual encrypted native v1 file; unlock must not write it.
            using var old = new Workspace(Path.Combine(root, "v1"));
            var salt = RandomNumberGenerator.GetBytes(32);
            var oldKey = CryptoStore.Derive("old-version-passphrase", salt);
            var bytes = CryptoStore.Encrypt(new WorkspaceData { Version = 1 }, oldKey, salt);
            CryptoStore.WriteAtomic(old.FilePath, bytes);
            old.Unlock("old-version-passphrase", false);
            Check(
                File.ReadAllBytes(old.FilePath).SequenceEqual(bytes),
                "v1 unlock migrates in memory without writing"
            );
            old.Change(d =>
            {
                d.Servers.Add(new Server { Name = "Upgraded", Host = "192.0.2.1" });
                return true;
            });
            Check(
                File.ReadAllBytes(old.FilePath + ".pre-v2").SequenceEqual(bytes)
                    && old.Clone().Version == 2,
                "first v2 write retains original encrypted checkpoint"
            );
            old.Change(d =>
            {
                d.Servers[0].Name = "Updated";
                return true;
            });
            Check(
                File.ReadAllBytes(old.FilePath + ".pre-v2").SequenceEqual(bytes),
                "later changes preserve upgrade checkpoint"
            );
            old.ChangePassword("old-version-passphrase", "new-version-passphrase");
            var envelope = CryptoStore.Read(old.FilePath + ".pre-v2");
            var newKey = CryptoStore.Derive("new-version-passphrase", envelope.Salt);
            Check(
                CryptoStore.Decrypt(envelope, newKey).Servers.Count == 0,
                "passphrase change also rekeys upgrade checkpoint"
            );
            CryptographicOperations.ZeroMemory(oldKey);
            CryptographicOperations.ZeroMemory(newKey);
            Console.WriteLine($"{checks} workspace feature checks passed.");
        }
        finally
        {
            Directory.Delete(root, true);
        }
    }
}
