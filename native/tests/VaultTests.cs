using System.Text;
using System.Text.Json;

namespace Organizer;

internal static class VaultTests
{
    const string Seed = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    const string Shared = "synthetic-shared-marker";
    const string Master = "synthetic-local-master";
    const string ImportMarker = "synthetic-export-private";
    static int checks;
    static void Check(bool ok, string explanation)
    {
        if (!ok) throw new Exception("Vault: " + explanation);
        checks++;
        Console.WriteLine("PASS vault " + explanation);
    }

    static async Task Reject(Func<Task> action, string test)
    {
        try { await action(); }
        catch (Exception ex) when (ex is InvalidDataException or InvalidOperationException)
        {
            Check(!ex.Message.Contains(ImportMarker) && !ex.Message.Contains(Seed), test);
            return;
        }
        throw new Exception("Vault accepted invalid input: " + test);
    }

    internal static async Task Run()
    {
        // RFC 6238, Appendix B, Unix time 59. Check all three digests.
        foreach (var (algorithm, key, expected) in new[]
        {
            ("SHA1", Seed, "94287082"),
            ("SHA256", Seed + "GEZDGNBVGY3TQOJQGEZA", "46119246"),
            ("SHA512", Seed + Seed + Seed + "GEZDGNA", "90693936"),
        })
        {
            var code = Authenticator.At($"otpauth://totp/Fixture?secret={key}&digits=8&algorithm={algorithm}", 59);
            Check(code.Value == expected && code.ValidUntil == 60, "TOTP vector " + algorithm);
        }
        Check(Authenticator.At(Seed, 59).Value == "287082"
            && Authenticator.At($"otpauth://totp/Example?secret={Seed}&period=60", 119).ValidUntil == 120,
            "Base32 and custom TOTP period");
        var root = Directory.CreateTempSubdirectory("itop-vault-tests-").FullName;
        try
        {
            using var workspace = new Workspace(Path.Combine(root, "store"));
            using var broker = new Broker(workspace);
            var api = new Api(workspace) { Broker = broker };
            workspace.Locked = api.ClearPreviews;
            workspace.Unlock(Master, true);
            async Task<JsonElement> Call(string method, object args) => JsonSerializer.SerializeToElement(
                await api.Call(method, JsonSerializer.SerializeToElement(args, Json.Options)), Json.Options);
            Task<JsonElement> Snapshot() => Call("snapshot", new { });
            foreach (var id in new[] { "host1", "host2", "host3" })
                await Call("save-server", new { server = new { id, name = id, host = id + ".example", protocol = "RDP", project = "Shared" } });
            var credential = new { name = "First", id = "first", username = "operator", serverId = "host1",
                serverIds = new[] { "host2" }, secret = Shared, totp = Seed, expiresOn = "2028-03-01", reminderDays = 1 };
            await Reject(() => Call("save-credential", new { credential }), "sharing requires explicit confirmation");
            await Call("save-credential", new { credential, confirmSharing = true });
            await Call("save-credential", new { credential = new { name = "Second", id = "second", username = "other", serverId = "host2", secret = Shared } });
            await Call("save-credential", new { credential = new { name = "Weak", id = "weak", secret = "Password123456789!" } });
            await Call("save-credential", new { credential = new { name = "Strong", id = "strong", secret = "7v&Zy_aB#L3mk5AeXn" } });
            var snapshot = await Snapshot();
            var health = snapshot.GetProperty("credentialHealth");
            Check(!snapshot.GetRawText().Contains(Shared) && !snapshot.GetRawText().Contains(Seed)
                && health.GetProperty("first").GetProperty("hasTotp").GetBoolean(), "snapshot contains metadata only");
            Check(health.GetProperty("first").GetProperty("remindOn").GetString() == "2028-02-29", "reminder crosses leap day");
            Check(health.GetProperty("first").GetProperty("reused").GetBoolean()
                && health.GetProperty("second").GetProperty("reused").GetBoolean(), "reuse detected inside current vault");
            Check(health.GetProperty("weak").GetProperty("strength").GetInt32() == 0
                && health.GetProperty("strong").GetProperty("strength").GetInt32() == 3, "strength and common password pattern");
            await Reject(() => Call("save-credential", new { credential = new { name = "Invalid", secret = Shared, expiresOn = "2027-02-29" } }), "invalid expiry rejected");
            foreach (var otp in new[] { Seed + "*", $"otpauth://hotp/x?secret={Seed}", $"otpauth://totp/x?secret={Seed}&algorithm=MD5",
                         $"otpauth://totp/x?secret={Seed}&digits=9", $"otpauth://totp/x?secret={Seed}&secret={Seed}" })
                await Reject(() => Call("save-credential", new { credential = new { name = "Invalid", secret = Shared, totp = otp } }), "invalid TOTP rejected without disclosing seed");
            await Reject(() => Call("save-credential", new { credential = new { name = "Invalid", secret = Shared, serverIds = new[] { "unknown" } }, confirmSharing = true }), "unknown group server rejected");
            await Call("save-rdp-profile", new { id = "host2", credentialId = "first" });
            await Reject(() => Call("save-rdp-profile", new { id = "host3", credentialId = "first" }), "same project does not grant access implicitly");
            var data = workspace.Clone();
            var profile = data.Servers.Single(s => s.Id == "host2").Rdp!;
            var route = new RdpProfiles(data).Resolve("host2", profile, "second");
            Check(route.Login!.Id == "second" && route.User == "other" && route.Binding == profile.Binding && profile.CredentialId == "first",
                "one-off account selection preserves saved profile and target binding");
            await Reject(() => Call("rdp-open", new { id = "host3", credentialId = "first" }), "ad hoc account must be linked");
            for (int i = 1; i <= 7; i++)
                await Call("save-credential", new { credential = new { name = "First", id = "first", username = "operator", serverId = "host1", secret = "rotated-value-" + i } });
            workspace.Lock();
            await Reject(() => Call("totp-code", new { id = "first" }), "locked vault denies one-time codes");
            workspace.Unlock(Master, false);
            var encrypted = File.ReadAllText(workspace.FilePath);
            Check(!encrypted.Contains("rotated-value-") && !encrypted.Contains(Seed), "history and seed encrypted at rest");
            snapshot = await Snapshot();
            var first = snapshot.GetProperty("credentialHealth").GetProperty("first");
            var versions = first.GetProperty("history");
            Check(!snapshot.GetRawText().Contains("rotated-value-") && versions.GetArrayLength() == 5
                && !first.GetProperty("reused").GetBoolean(), "five metadata-only versions, reuse recalculated");
            Check((await Call("reveal-credential", new { id = "first", replacedAt = versions[0].GetProperty("replacedAt") })).GetString() == "rotated-value-6", "reveal a specific former password");
            Check((await Call("totp-code", new { id = "first" })).GetProperty("value").GetString()!.Length == 6, "encrypted seed survives edits and reopen");
            var before = workspace.Clone();
            var mine = Json.Clone(before); var theirs = Json.Clone(before);
            mine.Credentials[0].Secret = "mine-private"; theirs.Credentials[0].Secret = "theirs-private";
            mine.Credentials[0].PasswordHistory = [new("mine-old-private", 123)];
            theirs.Credentials[0].PasswordHistory = [new("theirs-old-private", 456)];
            mine.Credentials[0].Totp = $"otpauth://totp/mine?secret={Seed}";
            theirs.Credentials[0].Totp = $"otpauth://totp/theirs?secret={Seed}";
            var comparison = SharedMerge.Compare(before, mine, theirs);
            var view = Json.Write(comparison);
            Check(comparison.Conflicts.Length == 2 && comparison.Conflicts.All(c => c.Hidden)
                && !view.Contains(Seed) && !view.Contains("-private") && !view.Contains("rotated-value"),
                "team comparison hides all factors and treats password plus history as one choice");
            var merged = SharedMerge.Resolve(before, mine, theirs, comparison.Conflicts.ToDictionary(c => c.Key, _ => "mine"));
            Check(merged.Credentials[0].Secret == "mine-private" && merged.Credentials[0].PasswordHistory![0].Secret == "mine-old-private",
                "team merge keeps the selected password's history");
            await Call("save-credential", new { credential = new { id = "first", name = "First", serverId = "host1", serverIds = Array.Empty<string>(), secret = "" }, removeTotp = true, clearHistory = true });
            var cleared = workspace.Clone();
            Check(cleared.Credentials[0].Totp is null && cleared.Credentials[0].PasswordHistory is null
                && cleared.Servers.Single(s => s.Id == "host2").Rdp is null, "remove TOTP, erase history and revoke shared profile");
            async Task<JsonElement> Preview(string file, string content)
            {
                var path = Path.Combine(root, file);
                await File.WriteAllTextAsync(path, content);
                return await Call("preview-vault-import", new { path });
            }
            Task<JsonElement> Apply(JsonElement preview, bool confirmed = true) => Call("apply-vault-import", new { id = preview.GetProperty("id"), confirmed });
            var json = Json.Write(new { encrypted = false, items = new[] { new { name = "BW", login = new { username = "person", password = ImportMarker, totp = Seed,
                uris = new[] { new { uri = "https://example.org/sensitive-path?token=a" } } } } } });
            var plan = await Preview("vault.json", json);
            Check(!plan.GetRawText().Contains(ImportMarker) && !plan.GetRawText().Contains(Seed) && !plan.GetRawText().Contains("person")
                && plan.GetProperty("totp").GetInt32() == 1, "Bitwarden preview returns counts only");
            await Reject(() => Apply(plan,false), "import requires confirmation");
            await File.WriteAllTextAsync(Path.Combine(root, "vault.json"), json.Replace("person","changed"));
            await Reject(() => Apply(plan), "changed export invalidates preview");
            plan = await Preview("vault.json", json);
            await Apply(plan);
            await Reject(() => Apply(plan), "import preview is single-use");
            Check((await Preview("vault.json", json)).GetProperty("duplicates").GetInt32() == 1, "duplicate exports skipped");
            Check(workspace.Clone().Credentials.Last() is { ServerId: "", Url: "https://example.org", Totp: Seed }, "imports never infer links and remove URL path and query");
            await Apply(await Preview("kee.csv", "Account,Login Name,Password,Web Site,Comments\n\"Mail, Personal\",alice,\" x\"\"y \",https://example.org,\"a\nb\"\n"));
            Check(workspace.Clone().Credentials.Last() is { Name: "Mail, Personal", Secret: " x\"y " }, "KeePass quoted CSV with multiline notes and preserved spaces");
            await Apply(await Preview("bw.csv", "type,name,login_username,login_password,login_totp\nlogin,Bit Account,user,fixture," + Seed));
            Check(workspace.Clone().Credentials.Last().Totp == Seed, "Bitwarden CSV TOTP");
            await Apply(await Preview("rdm.csv", "Name;Domain;UserName;Password\nRDM;LAB;user;field"));
            Check(workspace.Clone().Credentials.Last() is { Name: "RDM", Username: @"LAB\user" }, "Devolutions CSV retains the domain");
            await Apply(await Preview("rdm.xml", "<Connections><Connection><Name>Lab</Name><UserName>alice</UserName><Password>one</Password></Connection></Connections>"));
            Check(workspace.Clone().Credentials.Last().Secret == "one", "Devolutions XML");
            await Apply(await Preview("rdm.json", """{"Connections":[{"Name":"Entry","Credentials":{"UserName":"a","Password":"two"}}]}"""));
            Check(workspace.Clone().Credentials.Last().Secret == "two", "Devolutions JSON");
            var entry = "<String><Key>Title</Key><Value>Mail</Value></String><String><Key>Password</Key><Value>test</Value></String>";
            await Apply(await Preview("keepass.xml", $"<KeePassFile><Root><Group><Entry>{entry}<History><Entry>{entry}</Entry></History></Entry></Group></Root></KeePassFile>"));
            Check(workspace.Clone().Credentials.Count(c => c.Name == "Mail") == 1, "KeePass XML excludes old versions");
            await Reject(() => Preview("bad.xml", $"<!DOCTYPE x [<!ENTITY x SYSTEM 'file:///{ImportMarker}'>]><KeePassFile/>"), "XML entities disabled");
            await Reject(() => Preview("bad.csv", "Name,Username,Password\na,b,\"" + ImportMarker), "malformed CSV never echoes source rows");
            await Reject(() => Preview("bad.json", json.Replace("false","true")), "encrypted exports rejected");
            await Reject(() => Preview("protected.xml", "<Connections><Connection><Name>Private</Name><PasswordEncrypted>true</PasswordEncrypted><Password>cipher</Password></Connection></Connections>"), "RDM encrypted password skipped");
            await Reject(() => Preview("protected.json", """{"connections":[{"name":"Private","credentials":{"isEncrypted":true,"password":"cipher"}}]}"""), "encrypted nested credentials skipped");
            plan = await Preview("vault.json", json);
            workspace.Lock();
            workspace.Unlock(Master, false);
            await Reject(() => Apply(plan), "lock invalidates pending import");
            Check(workspace.Clone().Credentials.Any(c => c.Name == "BW" && c.Secret == ImportMarker), "import survives encrypted reload");
        }
        finally { Directory.Delete(root, true); }
        Console.WriteLine($"{checks} vault checks passed.");
    }
}
