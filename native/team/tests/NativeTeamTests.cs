using System.Diagnostics;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using Microsoft.AspNetCore.Hosting.Server;
using Microsoft.AspNetCore.Hosting.Server.Features;
using Microsoft.AspNetCore.Http;
using Microsoft.AspNetCore.Builder;
using Microsoft.Extensions.DependencyInjection;
using Organizer;
using Organizer.Team;
using DataJson = Organizer.Json;

static partial class NativeTeamTests
{
    public static async Task Run(string helper)
    {
        var root = Path.Combine(Path.GetTempPath(), "itop-native-teams-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(root);
        var servicePath = Path.Combine(root, "service");
        await using var service = TeamServer.Build(["--urls", "http://127.0.0.1:0", "--data-dir", servicePath, "--Logging:LogLevel:Default", "None"]);
        TaskCompletionSource? block = null;
        var entered = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        service.Use(async (context, next) =>
        {
            if (context.Request.Method == "PUT" && block is { } wait)
            {
                entered.TrySetResult();
                try { await wait.Task.WaitAsync(context.RequestAborted); }
                catch (OperationCanceledException) when (context.RequestAborted.IsCancellationRequested) { return; }
            }
            await next(context);
        });
        await service.StartAsync();
        var address = service.Services.GetRequiredService<IServer>().Features.Get<IServerAddressesFeature>()!.Addresses.Single();
        const string master = "native-team-test-master-passphrase";
        int passed = 0;
        void Check(bool condition, string message) { if (!condition) throw new Exception("FAILED native team: " + message); passed++; Console.WriteLine("PASS native team " + message); }
        async Task Reject(Func<Task> action, string code, string message)
        {
            try { await action(); throw new Exception("Unexpected acceptance: " + message); }
            catch (TeamFailure exception) { Check(exception.Code == code, message); }
        }
        using var alice = new Fixture(Path.Combine(root, "alice"), helper, master);
        using var bob = new Fixture(Path.Combine(root, "bob"), helper, master);
        using var clara = new Fixture(Path.Combine(root, "clara"), helper, master);
        try
        {
            await VerifySupportInventory(address, File.ReadAllText(Path.Combine(servicePath, "bootstrap.token")), root, helper, master, Check);
            await VerifyHistory(address, servicePath, root, helper, master, Check);
            const string portal = "https://desktop.example.org/guacamole/#/client/MQBjAG15c3Fs";
            var serverId = (await alice.Call("save-server", new { server = new Server { Name = "Shared fixture", Host = "192.0.2.45", User = "deploy", GuacamoleUrl = portal } })).GetString()!;
            var tab = new { contextId = "local", id = serverId, protocol = "SSH", slot = 1, alias = "local-tab-marker", group = "private-group" };
            await alice.Call("save-tab-label", tab);
            await alice.Call("generate-key", new { name = "Shared fixture key", serverId });
            const string syntheticSeed = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
            await alice.Call("save-credential", new { credential = new Credential { Name = "Shared login", ServerId = serverId,
                Secret = "shared-password-marker", Totp = syntheticSeed, ExpiresOn = "2028-04-15" } });
            alice.Workspace.Change(d =>
            {
                d.Settings.BackupPassphrase = "personal-backup-passphrase-marker";
                d.HostPins.Add(new("192.0.2.45", 22, "SHA256:" + Convert.ToBase64String(SHA256.HashData("fixture"u8)).TrimEnd('='), DateTimeOffset.UtcNow.ToUnixTimeSeconds()));
                d.Audit.Add(new(1, serverId, "Personal client", "fixture", "personal-audit-marker", ""));
                return true;
            });
            var beforeUpgrade = File.ReadAllBytes(alice.Workspace.FilePath);
            var a = await alice.Call("team-prepare", new { }); var aId = a.GetProperty("id").GetString()!;
            Check(File.ReadAllBytes(alice.Workspace.FilePath + ".pre-v3").SequenceEqual(beforeUpgrade), "first team save preserves exact encrypted pre-v3 checkpoint");
            var rootStorage = Storage(alice.Workspace, master);
            Check(rootStorage.Teams.Count == 1 && rootStorage.Teams[0].Identity.Contains("AGE-SECRET-KEY-1"), "identity and member token persist only inside encrypted local root");
            var privateIdentity = rootStorage.Teams[0].Identity; var memberToken = rootStorage.Teams[0].Token;
            var bounded = rootStorage.Teams[0].BackupSettings!.TabLabels = Enumerable.Range(1, 10_000)
                .Select(i => new TabLabel($"server-{i}", "SSH", 1, "Shell", "")).ToList();
            rootStorage.Check();
            bounded.Add(new TabLabel(serverId, "SSH", 1, "Extra", ""));
            try { rootStorage.Check(); throw new Exception("Oversized team profile accepted"); }
            catch (InvalidDataException e) when (e.Message.Contains("Tabzuordnungen"))
            {
                Check(true, "device store validates the 10,000 tab label limit on each team profile");
            }
            Check(!File.ReadAllText(alice.Workspace.FilePath).Contains(privateIdentity) && !File.ReadAllText(alice.Workspace.FilePath).Contains(memberToken), "local root does not expose team credentials");
            await alice.Call("team-create", new { profileId = aId, address, name = "Shared test workspace", memberName = "Alice", bootstrap = File.ReadAllText(Path.Combine(servicePath, "bootstrap.token")), shareLocal = true, confirmed = true });
            await alice.Call("team-select", new { id = aId });
            var aContext = alice.Snapshot().GetProperty("context");
            Check(aContext.GetProperty("shared").GetBoolean() && aContext.GetProperty("role").GetString() == "admin", "explicit selection opens shared workspace as administration");
            Check(alice.ContextChanges > 0, "context switch revokes prior session context");
            var created = Storage(alice.Workspace, master).Teams.Single();
            using var protocol = new TeamClient(address);
            var remote = await protocol.Get(created.TeamId, created.Token);
            await VerifyTeamFileProtection(root, helper, master, created, remote, Check);
            var crypto = new AgeCrypto(helper);
            var plain = await crypto.Decrypt(created.Identity, remote.Ciphertext);
            var plainText = Encoding.UTF8.GetString(plain); CryptographicOperations.ZeroMemory(plain);
            Check(plainText.Contains("shared-password-marker") && plainText.Contains("PRIVATE KEY"), "explicitly shared payload preserves passwords and private keys");
            Check(!plainText.Contains("personal-backup-passphrase-marker") && !plainText.Contains("personal-audit-marker")
                && !plainText.Contains("hostPins") && !plainText.Contains(privateIdentity) && !plainText.Contains(memberToken), "shared projection excludes settings, host confirmations, audit and team credentials");
            Check(!plainText.Contains("tabLabels") && !plainText.Contains(tab.alias)
                && alice.Snapshot().GetProperty("tabLabels").GetArrayLength() == 0,
                "team creation with the same server ID does not carry local tab labels");
            await alice.Call("save-tab-label", tab with { contextId = aId, alias = "admin-tab" });
            var publicSnapshot = alice.Snapshot().GetRawText();
            Check(!publicSnapshot.Contains("shared-password-marker") && !publicSnapshot.Contains(privateIdentity) && !publicSnapshot.Contains(memberToken), "normal native snapshot omits all stored secrets");
            var b = await bob.Call("team-prepare", new { }); var bId = b.GetProperty("id").GetString()!;
            var invitation = await Invite(alice, "Bob", b.GetProperty("recipient").GetString()!, "reader");
            var beforePreview=SHA256.HashData(File.ReadAllBytes(bob.Workspace.FilePath));
            var previewInvitation=await bob.Call("team-preview-invitation",new{invitation,requestId=99});
            var privateInvitation=DataJson.Read<Workspace.InvitationCode>(invitation);
            Check(previewInvitation.GetProperty("address").GetString()==address+"/" && !previewInvitation.GetRawText().Contains(privateInvitation.Token)
                && SHA256.HashData(File.ReadAllBytes(bob.Workspace.FilePath)).SequenceEqual(beforePreview),"invitation preview exposes service address without token or persistence");
            await bob.Call("team-join", new { profileId = bId, invitation });
            await bob.Call("team-select", new { id = bId });
            Check(bob.Snapshot().GetProperty("tabLabels").GetArrayLength() == 0, "joining a team does not inherit another member's labels");
            var previousRevision = (await protocol.Get(created.TeamId, created.Token)).Revision;
            await bob.Call("save-tab-label", tab with { contextId = bId, alias = "reader-tab" });
            Check((await protocol.Get(created.TeamId, created.Token)).Revision == previousRevision,
                "a reader saves a private tab label without advancing the service revision");
            Check(bob.Workspace.Clone().Servers.Single().GuacamoleUrl == portal,
                "a fully shared server retains its Guacamole link on the second client");
            var sharedLogin = bob.Workspace.Clone().Credentials.Single();
            Check(sharedLogin.Totp == syntheticSeed && sharedLogin.ExpiresOn == "2028-04-15"
                && !bob.Snapshot().GetRawText().Contains(syntheticSeed)
                && (await bob.Call("totp-code", new { id = sharedLogin.Id })).GetProperty("value").GetString()!.Length == 6,
                "readers can request a code, while the seed stays out of snapshots");
            Check(bob.Workspace.Clone().Credentials.Single().Secret == "shared-password-marker"
                && bob.Workspace.Clone().PrivateKeys.Count == 1 && bob.Workspace.Clone().HostPins.Count == 0
                && bob.Workspace.Clone().Audit.Count == 0 && bob.Workspace.Clone().Settings.BackupPassphrase.Length == 0, "second native client joins with associations intact and its own personal state");
            await VerifyBackupIsolation(bob, bId, root, master, Check);
            Check(bob.Snapshot().GetProperty("tabLabels")[0].GetProperty("alias").GetString() == "reader-tab"
                && alice.Snapshot().GetProperty("tabLabels")[0].GetProperty("alias").GetString() == "admin-tab",
                "reopen, backup and profile switches preserve separate labels for two members");
            var changed = DataJson.Clone(bob.Workspace.Clone().Servers.Single()); changed.Purpose = "not allowed";
            await Reject(async () => { await bob.Edit("save-server", new { server = changed }); }, "ROLE_REQUIRED", "reader denied before native mutation");
            bob.Workspace.Change(d => { d.Settings.IdleMinutes = 20; d.Audit.Add(new(2, serverId, "Bob", "fixture", "bob-only-audit", "")); return true; });
            await alice.Call("team-refresh", new { });
            Check(alice.Workspace.Clone().Settings.IdleMinutes == 15 && alice.Workspace.Clone().Audit.All(e => e.Result != "bob-only-audit"), "reader may change personal settings/audit without sharing them");
            var c = await clara.Call("team-prepare", new { }); var cId = c.GetProperty("id").GetString()!;
            await clara.Call("team-join", new { profileId = cId, invitation = await Invite(alice, "Clara", c.GetProperty("recipient").GetString()!, "editor") });
            await clara.Call("team-select", new { id = cId });
            await alice.Call("team-refresh", new { });
            var aliceDraft = DataJson.Clone(alice.Workspace.Clone().Servers.Single()); aliceDraft.Purpose = "Alice committed";
            var claraDraft = DataJson.Clone(clara.Workspace.Clone().Servers.Single()); claraDraft.Owner = "Clara draft";
            await alice.Edit("save-server", new { server = aliceDraft });
            await Reject(async () => { await clara.Edit("save-server", new { server = claraDraft }); }, "REVISION_CONFLICT", "stale native client receives conflict instead of overwriting");
            Check(clara.Snapshot().GetProperty("context").GetProperty("conflict").GetBoolean()
                && Storage(clara.Workspace, master).Teams.Single().Pending?.Kind == "write", "conflicting draft remains in encrypted persistent outbox");
            Check(Directory.GetFiles(clara.Workspace.DirectoryPath, "*.base-*").Length > 0
                && Directory.GetFiles(clara.Workspace.DirectoryPath, "team-*").All(path =>
                    File.ReadAllBytes(path).AsSpan().IndexOf("Shared test workspace"u8) < 0),
                "new cache and conflict files keep team metadata encrypted on disk");
            await clara.Call("team-refresh", new { });
            Check(clara.Workspace.Clone().Servers.Single().Purpose == "Alice committed" && Storage(clara.Workspace, master).Teams.Single().Pending is not null,
                "refresh shows latest shared data while retaining local draft");
            var comparison = await clara.Call("team-compare", new { });
            var comparisonId = comparison.GetProperty("comparisonId").GetGuid();
            var comparisonPage = await clara.Call("team-comparison-page", new { comparisonId, entryOffset = 0, conflictOffset = 0 });
            Check(comparisonPage.GetProperty("entriesTotal").GetInt32() == 1 && comparisonPage.GetProperty("comparisonId").GetGuid() == comparisonId,
                "cached comparison pages remain bound to the draft and service revision");
            Check(comparison.GetProperty("conflicts").GetArrayLength() == 0 && comparison.GetProperty("entries").GetArrayLength() > 0
                && !comparison.GetRawText().Contains("shared-password-marker"), "three-way comparison exposes metadata and recognizes independent field edits");
            await clara.Call("team-resolve", new { pendingId = comparison.GetProperty("pendingId").GetGuid(), remoteRevision = comparison.GetProperty("currentRevision").GetInt64(), choices = new Dictionary<string, string>(), confirmed = true });
            Check(clara.Workspace.Clone().Servers.Single().Purpose == "Alice committed" && clara.Workspace.Clone().Servers.Single().Owner == "Clara draft",
                "three-way resolution preserves both independent field changes");
            Check(clara.Workspace.Clone().Servers.Single().GuacamoleUrl == portal, "merging edits retains the Guacamole link");
            Check(Storage(clara.Workspace, master).Teams.Single().Pending is null, "confirmed merge clears durable outbox only after service confirmation");
            try { await clara.Call("team-comparison-page", new { comparisonId, entryOffset = 0, conflictOffset = 0 }); throw new Exception("Completed comparison accepted"); }
            catch (InvalidOperationException) { Check(true, "resolving a draft invalidates every old comparison page"); }
            var formContext = clara.Snapshot().GetProperty("context").Clone();
            var editBase = await clara.Call("team-edit-begin", new { contextId = formContext.GetProperty("id").GetString(), baseRevision = formContext.GetProperty("revision").GetInt64(), requestId = 123L });
            var leasedDraft = DataJson.Clone(clara.Workspace.Clone().Servers.Single()); leasedDraft.Os = "Clara typed while form open";
            await alice.Call("team-refresh", new { });
            var updatedWhileOpen = DataJson.Clone(alice.Workspace.Clone().Servers.Single()); updatedWhileOpen.Network = "Alice updated during open form";
            await alice.Edit("save-server", new { server = updatedWhileOpen });
            await clara.Call("team-refresh", new { });
            await Reject(async () => { await clara.Call("save-server", new { server = leasedDraft, contextId = formContext.GetProperty("id").GetString(), baseRevision = formContext.GetProperty("revision").GetInt64(), editToken = editBase.GetProperty("editToken").GetString() }); },
                "REVISION_CONFLICT", "leased form stages its original basis even after background refresh");
            var leasedComparison = await clara.Call("team-compare", new { });
            Check(leasedComparison.GetProperty("conflicts").GetArrayLength() == 0, "open form retains original server basis for three-way comparison");
            await clara.Call("team-resolve", new { pendingId = leasedComparison.GetProperty("pendingId").GetGuid(), remoteRevision = leasedComparison.GetProperty("currentRevision").GetInt64(), choices = new Dictionary<string, string>(), confirmed = true });
            Check(clara.Workspace.Clone().Servers.Single().Os == "Clara typed while form open" && clara.Workspace.Clone().Servers.Single().Network == "Alice updated during open form",
                "leased form merge retains background changes without rebasing user input");
            var edit = DataJson.Clone(clara.Workspace.Clone().Servers.Single()); edit.Owner = "Clara committed";
            await clara.Edit("save-server", new { server = edit });
            await alice.Call("team-refresh", new { });
            Check(alice.Workspace.Clone().Servers.Single().Owner == "Clara committed", "editor changes reach another native client");
            var cachedBefore = File.ReadAllBytes(alice.Workspace.FilePath);
            var revisionBefore = alice.Snapshot().GetProperty("context").GetProperty("revision").GetInt64();
            await alice.Call("team-refresh", new { });
            Check(File.ReadAllBytes(alice.Workspace.FilePath).SequenceEqual(cachedBefore)
                && alice.Snapshot().GetProperty("context").GetProperty("revision").GetInt64() == revisionBefore, "unchanged metadata poll does not rewrite the encrypted root");

            var oldContext = clara.Snapshot().GetProperty("context").Clone();
            var alicePassword = DataJson.Clone(alice.Workspace.Clone().Credentials.Single()); alicePassword.Secret = "alice-new-password-marker";
            var claraPassword = DataJson.Clone(clara.Workspace.Clone().Credentials.Single()); claraPassword.Secret = "clara-new-password-marker";
            await alice.Edit("save-credential", new { credential = alicePassword });
            await Reject(async () => { await clara.Edit("save-credential", new { credential = claraPassword }); }, "REVISION_CONFLICT", "concurrent secret edits retain a conflict without exposing either value");
            var secretComparison = await clara.Call("team-compare", new { });
            var conflicts = secretComparison.GetProperty("conflicts").EnumerateArray().ToArray();
            Check(!secretComparison.GetRawText().Contains(syntheticSeed) && !secretComparison.GetRawText().Contains("shared-password-marker"),
                "team comparison hides the authenticator and previous passwords");
            Check(conflicts.Length == 1 && conflicts[0].GetProperty("hidden").GetBoolean()
                && !secretComparison.GetRawText().Contains("alice-new-password-marker") && !secretComparison.GetRawText().Contains("clara-new-password-marker"), "secret conflict comparison is redacted on all three sides");
            var choices = conflicts.ToDictionary(e => e.GetProperty("key").GetString()!, _ => "mine");
            var secretView = await clara.Call("team-comparison-value", new { comparisonId = secretComparison.GetProperty("comparisonId").GetGuid(), kind = "conflict", key = conflicts[0].GetProperty("key").GetString(), side = "mine", offset = 0 });
            Check(secretView.GetProperty("value").GetProperty("text").GetString() == "Gespeicherter Inhalt (verborgen)" && !secretView.GetRawText().Contains("clara-new-password-marker"),
                "full-value endpoint cannot reveal the secret hidden by the comparison");
            var expiredComparison = secretComparison.GetProperty("comparisonId").GetGuid();
            clara.Workspace.Lock(); clara.Workspace.Unlock(master, false); await clara.Call("team-select", new { id = cId });
            try { await clara.Call("team-comparison-value", new { comparisonId = expiredComparison, kind = "conflict", key = conflicts[0].GetProperty("key").GetString(), side = "mine", offset = 0 }); throw new Exception("Unlocked old comparison accepted"); }
            catch (InvalidOperationException) { Check(true, "locking and reopening the same profile does not revive a comparison capability"); }
            secretComparison = await clara.Call("team-compare", new { });
            if (!OperatingSystem.IsWindows())
            {
                var pendingBefore = Storage(clara.Workspace, master).Teams.Single().Pending!.OperationId;
                var previousPath = clara.Workspace.FilePath + ".previous"; var previousBytes = File.ReadAllBytes(previousPath);
                File.Delete(previousPath); var sentinel = Path.Combine(root, "untouched"); File.WriteAllText(sentinel, "untouched");
                File.CreateSymbolicLink(previousPath, sentinel);
                try
                {
                    await clara.Call("team-resolve", new { pendingId = secretComparison.GetProperty("pendingId").GetGuid(), remoteRevision = secretComparison.GetProperty("currentRevision").GetInt64(), choices, confirmed = true });
                    throw new Exception("Failed outbox replacement accepted");
                }
                catch (IOException)
                {
                    Check(Storage(clara.Workspace, master).Teams.Single().Pending!.OperationId == pendingBefore && File.ReadAllText(sentinel) == "untouched",
                        "failed replacement of pending merge preserves original outbox and file targets");
                }
                File.Delete(previousPath); File.WriteAllBytes(previousPath, previousBytes);
                secretComparison = await clara.Call("team-compare", new { });
                Check(secretComparison.GetProperty("conflicts").GetArrayLength() == 1, "original draft remains decryptable after failed outbox replacement");
            }
            var beforeChoices = File.ReadAllBytes(clara.Workspace.FilePath);
            var cachedChoices = await clara.Call("team-comparison-choices", new { comparisonId = secretComparison.GetProperty("comparisonId").GetGuid(), choices });
            Check(cachedChoices.GetProperty("selectedCount").GetInt32() == 1 && File.ReadAllBytes(clara.Workspace.FilePath).SequenceEqual(beforeChoices),
                "bounded selection remains transient until explicit merge confirmation");
            await clara.Call("team-resolve", new { comparisonId = secretComparison.GetProperty("comparisonId").GetGuid(), confirmed = true });
            await alice.Call("team-refresh", new { });
            Check(alice.Workspace.Clone().Credentials.Single().Secret == "clara-new-password-marker", "explicit secret-conflict choice is committed while preserving metadata");
            Check(alice.Workspace.Clone().Credentials.Single().PasswordHistory?.Single().Secret == "shared-password-marker",
                "the selected password history survives encrypted team synchronization");
            await Reject(async () => { await clara.Call("save-server", new { server = clara.Workspace.Clone().Servers.Single(), contextId = oldContext.GetProperty("id").GetString(), baseRevision = oldContext.GetProperty("revision").GetInt64() }); },
                "REVISION_CONFLICT", "a stale open form is rejected after background refresh");

            block = new(TaskCreationOptions.RunContinuationsAsynchronously);
            var stalled = DataJson.Clone(clara.Workspace.Clone().Servers.Single()); stalled.Owner = "After cancelled response";
            var writing = Task.Run(async () => await clara.Edit("save-server", new { server = stalled }));
            await entered.Task.WaitAsync(TimeSpan.FromSeconds(5));
            var granting = Task.Run(async () => await clara.Call("grant-catalog", new { label = "Blocked shared grant fixture", minutes = 1 }));
            var grantDeadline = Stopwatch.StartNew();
            while ((!Directory.Exists(Path.Combine(clara.Workspace.DirectoryPath, "clients"))
                || Directory.GetFiles(Path.Combine(clara.Workspace.DirectoryPath, "clients")).Length == 0) && grantDeadline.Elapsed < TimeSpan.FromSeconds(3)) await Task.Delay(20);
            Check(Directory.GetFiles(Path.Combine(clara.Workspace.DirectoryPath, "clients")).Length == 1,
                "concurrent MCP grant reaches audit serialization during blocked write");
            _ = await Task.Run(clara.Snapshot).WaitAsync(TimeSpan.FromSeconds(2));
            Check(true, "waiting MCP audit does not hold the local snapshot gate");
            var watch = Stopwatch.StartNew(); clara.Workspace.Lock();
            Check(watch.Elapsed < TimeSpan.FromSeconds(1), "locking does not wait for a blocked shared network write");
            try { await writing; throw new Exception("Cancelled write succeeded"); }
            catch (OperationCanceledException) { Check(!clara.Workspace.Unlocked, "cancelled network result cannot unlock or repopulate workspace"); }
            try { await granting; throw new Exception("Stale grant completed after lock"); }
            catch (OperationCanceledException) { Check(Directory.GetFiles(Path.Combine(clara.Workspace.DirectoryPath, "clients")).Length == 0, "locking also cancels the queued audit and removes MCP credential profile"); }
            block.TrySetResult(); block = null;
            clara.Workspace.Unlock(master, false);
            await clara.Call("team-select", new { id = cId });
            Check(Storage(clara.Workspace, master).Teams.Single().Pending?.Kind == "write", "unconfirmed write survives lock and unlock");
            await clara.Call("team-retry", new { });
            var draftPreview = await clara.Call("preview-previous", new { password = master });
            Check(draftPreview.GetProperty("restoreImpact").GetProperty("profiles").EnumerateArray().Single()
                    .GetProperty("pending").GetString() == "write", "confirmed write retains a recoverable prior draft and its base");
            var draftFile = Directory.GetFiles(clara.Workspace.DirectoryPath, "*.draft-*").Single();
            var draftBytes = File.ReadAllBytes(draftFile);
            var rootBeforeFailedRecovery = File.ReadAllBytes(clara.Workspace.FilePath);
            File.Delete(draftFile);
            try
            {
                await clara.Call("restore-backup", new { id = draftPreview.GetProperty("id").GetString(), password = master, confirmed = true });
                throw new Exception("Recovery with missing draft accepted");
            }
            catch (InvalidDataException)
            {
                Check(File.ReadAllBytes(clara.Workspace.FilePath).SequenceEqual(rootBeforeFailedRecovery) && clara.Workspace.Unlocked,
                    "missing checkpoint sidecar aborts recovery before replacing the active vault");
            }
            CryptoStore.WriteAtomic(draftFile, draftBytes);
            await clara.Call("restore-backup", new { id = draftPreview.GetProperty("id").GetString(), password = master, confirmed = true });
            clara.Workspace.Unlock(master, false);
            // The first save rotates the restored root into .previous, including its draft references.
            await clara.Call("save-server", new { server = new Server { Name = "Local recovery marker", Host = "192.0.2.113" } });
            Check(Storage(clara.Workspace, master, ".previous").Teams.Single().Pending?.Kind == "write" && File.Exists(draftFile),
                "first save after recovery checkpoints the restored device root and retains its draft");
            await clara.Call("team-select", new { id = cId });
            await clara.Call("team-retry", new { });
            Check(Storage(clara.Workspace, master).Teams.Single().Pending is null,
                "restored draft and base support an idempotent retry against the real coordinator");
            Check(File.Exists(draftFile), "retry keeps the draft while .previous still points to it");
            await clara.Call("team-select", new { id = "local" });
            await clara.Call("save-server", new { server = new Server { Name = "Advance checkpoint", Host = "192.0.2.114" } });
            Check(Storage(clara.Workspace, master, ".previous").Teams.Single().Pending is null && !File.Exists(draftFile),
                "only a subsequent committed checkpoint releases the unreferenced draft");
            await clara.Call("team-select", new { id = cId });
            await alice.Call("team-refresh", new { });
            Check(alice.Workspace.Clone().Servers.Single().Owner == "After cancelled response", "retry uses persisted operation rather than losing cancelled draft");

            var backup = Path.Combine(root, "shared.itbackup");
            await alice.Call("backup", new { path = backup });
            var envelope = CryptoStore.Read(backup); var backupKey = CryptoStore.Derive(master, envelope);
            WorkspaceData recovered;
            try { recovered = CryptoStore.Decrypt(envelope, backupKey); }
            finally { CryptographicOperations.ZeroMemory(backupKey); }
            Check(recovered.Servers.Single().Id == serverId && recovered.Credentials.Single().ServerId == serverId && recovered.PrivateKeys.Count == 1,
                "shared backup preserves data and every tested association");
            var exportedText = DataJson.Write(recovered);
            Check(!exportedText.Contains("tabLabels") && !exportedText.Contains("admin-tab"),
                "team backup excludes private tab preferences");
            Check(!exportedText.Contains(privateIdentity) && !exportedText.Contains(memberToken) && !exportedText.Contains("teams"), "backup excludes team identities and automatic login");
            using (var restored = new Workspace(Path.Combine(root, "restored")))
            {
                restored.Replace(recovered, "restored-local-master-passphrase"); restored.Unlock("restored-local-master-passphrase", false);
                var snapshot = JsonSerializer.SerializeToElement(restored.Snapshot(), DataJson.Options);
                Check(!snapshot.GetProperty("context").GetProperty("shared").GetBoolean()
                    && snapshot.GetProperty("context").GetProperty("profiles").GetArrayLength() == 0, "backup restoration is a local vault and does not rejoin a team");
            }
            await clara.Call("team-refresh", new { });
            var revokeDraft = DataJson.Clone(clara.Workspace.Clone().Servers.Single()); revokeDraft.Owner = "Draft before revocation";
            var revokeRemote = DataJson.Clone(alice.Workspace.Clone().Servers.Single()); revokeRemote.Purpose = "Concurrent change before revocation";
            await alice.Edit("save-server", new { server = revokeRemote });
            await Reject(async () => { await clara.Edit("save-server", new { server = revokeDraft }); }, "REVISION_CONFLICT", "revocation fixture retains a pending conflicting draft");
            var revokeComparison = await clara.Call("team-compare", new { });
            await alice.Edit("team-revoke-member", new { id = Storage(clara.Workspace, master).Teams.Single().MemberId, confirmed = true });
            var previousContextChanges = clara.ContextChanges;
            await Reject(async () => { await clara.Call("team-compare", new { }); }, "ACCESS_DENIED", "comparison refresh detects revoked membership immediately");
            Check(clara.Snapshot().GetProperty("context").GetProperty("connection").GetString() == "revoked" && clara.ContextChanges > previousContextChanges,
                "failed comparison refresh revokes session context before the next polling interval");
            try { await clara.Call("team-comparison-page", new { comparisonId = revokeComparison.GetProperty("comparisonId").GetGuid(), entryOffset = 0, conflictOffset = 0 }); throw new Exception("Revoked cache accepted"); }
            catch (InvalidOperationException) { Check(true, "known revocation also invalidates cached comparison capabilities"); }
            var bobMember = Storage(bob.Workspace, master).Teams.Single().MemberId;
            await alice.Edit("team-revoke-member", new { id = bobMember, confirmed = true });
            await Reject(async () => { await bob.Call("team-refresh", new { }); }, "ACCESS_DENIED", "revoked member is rejected during native refresh");
            Check(bob.Snapshot().GetProperty("context").GetProperty("connection").GetString() == "revoked" && bob.ContextChanges >= 2, "known revocation invalidates native session context");
            Check(bob.Snapshot().GetProperty("tabLabels").GetArrayLength() == 0, "revoked profiles no longer expose labels");
            try { await bob.Call("reveal-credential", new { id = bob.Workspace.Clone().Credentials.Single().Id }); throw new Exception("Revoked read accepted"); }
            catch (InvalidOperationException exception) when (exception.Message.Contains("entzogen")) { Check(true, "known revocation blocks normal secret and connection access"); }

            alice.Workspace.ChangePassword(master, "changed-team-master-passphrase");
            foreach (var path in new[] { alice.Workspace.FilePath, alice.Workspace.FilePath + ".previous", alice.Workspace.FilePath + ".pre-v3" })
            {
                var e = CryptoStore.Read(path);
                try
                {
                    var oldKey = CryptoStore.Derive(master, e);
                    try { CryptoStore.DecryptStore(e, oldKey); throw new Exception("Old master still accepted"); }
                    finally { CryptographicOperations.ZeroMemory(oldKey); }
                }
                catch (System.IO.InvalidDataException) { }
            }
            alice.Workspace.Lock(); alice.Workspace.Unlock("changed-team-master-passphrase", false);
            Check(alice.Snapshot().GetProperty("tabLabels")[0].GetProperty("alias").GetString() == tab.alias,
                "rekey preserves the local label independently from the team profile");
            await alice.Call("team-select", new { id = aId });
            Check(alice.Snapshot().GetProperty("tabLabels")[0].GetProperty("alias").GetString() == "admin-tab",
                "rekey and synchronization preserve the personal team label");
            Check(alice.Workspace.Clone().Credentials.Single().Secret == "clara-new-password-marker", "master-passphrase change preserves team identity and rekeys recovery files");
            await alice.Call("team-select", new { id = "local" });
            var localOnly = (await alice.Call("save-server", new { server = new Server { Name = "After local recovery point", Host = "192.0.2.121" } })).GetString();
            var devicePreview = await alice.Call("preview-previous", new { password = "changed-team-master-passphrase" });
            var impact = devicePreview.GetProperty("restoreImpact");
            Check(impact.GetProperty("profiles").EnumerateArray().Single().GetProperty("name").GetString() == "Shared test workspace"
                && impact.GetProperty("removedServers").GetInt32() == 1 && !devicePreview.GetRawText().Contains(memberToken),
                "device recovery preview names the restored team and local removal without exposing its credentials");
            await alice.Call("restore-backup", new { id = devicePreview.GetProperty("id").GetString(), password = "changed-team-master-passphrase", confirmed = true });
            alice.Workspace.Unlock("changed-team-master-passphrase", false);
            Check(alice.Workspace.Clone().Servers.All(s => s.Id != localOnly)
                && alice.Snapshot().GetProperty("context").GetProperty("profiles").GetArrayLength() == 1,
                "restoring the previous device state reopens the original local servers and active team profile");
            await alice.Call("team-select", new { id = aId, offline = true });
            Check(alice.Workspace.Clone().Servers.Single().Id == serverId, "device recovery keeps the offline cache readable");
            await alice.Call("team-select", new { id = aId });
            Check(alice.Snapshot().GetProperty("context").GetProperty("role").GetString() == "admin",
                "restored admin credentials reconnect and synchronize with the real coordinator");
            await service.StopAsync();
            await alice.Call("team-select", new { id = aId, offline = true });
            Check(alice.Snapshot().GetProperty("context").GetProperty("connection").GetString() == "offline"
                && alice.Snapshot().GetProperty("context").GetProperty("readOnly").GetBoolean(), "explicit offline copy is visible and read only");
            var offlineEdit = DataJson.Clone(alice.Workspace.Clone().Servers.Single()); offlineEdit.Purpose = "must not commit offline";
            try { await alice.Edit("save-server", new { server = offlineEdit }); throw new Exception("Offline write accepted"); }
            catch (InvalidOperationException exception) when (exception.Message.Contains("Offline")) { Check(true, "offline writes cannot silently create a local replacement"); }
            await alice.Call("team-select", new { id = "local" });
            Check(alice.Workspace.Clone().Servers.Single().Purpose.Length == 0 && alice.Workspace.Clone().HostPins.Count == 1,
                "local vault remains independent and available without service");
            await Reject(async () => { await alice.Call("save-server", new { server = offlineEdit, contextId = aId, baseRevision = revisionBefore }); }, "REVISION_CONFLICT",
                "a late shared form cannot write into the local vault");
            await bob.Call("team-remove", new { id = bId, confirmed = true });
            Check(!bob.Snapshot().GetProperty("context").GetProperty("shared").GetBoolean()
                && bob.Snapshot().GetProperty("context").GetProperty("profiles").GetArrayLength() == 0, "remove local team access returns to independent local vault");
            Console.WriteLine($"Native team integration: {passed} checks passed.");
        }
        finally
        {
            block?.TrySetResult();
            await service.StopAsync();
            // Fixtures dispose before the directory is removed, including exclusive vault locks.
            alice.Dispose(); bob.Dispose(); clara.Dispose();
            await service.DisposeAsync();
            Directory.Delete(root, true);
        }
    }
    static WorkspaceStore Storage(Workspace workspace, string password, string suffix = "")
    {
        var envelope = CryptoStore.Read(workspace.FilePath + suffix); var key = CryptoStore.Derive(password, envelope);
        try { return CryptoStore.DecryptStore(envelope, key); }
        finally { CryptographicOperations.ZeroMemory(key); }
    }
    static async Task VerifyBackupIsolation(Fixture client, string team, string root, string master, Action<bool, string> check)
    {
        var directory = Path.Combine(root, "portable-backups");
        Task SetPlan(string id, string? target = null, int hours = 48) => client.Call("save-settings", new { backupContext = id, settings = new Settings
        {
            BackupDirectory = target ?? directory, BackupRetention = 1, BackupHours = hours,
        } });
        async Task<string> RestoredServer(string path)
        {
            var target = Path.Combine(root, "restored-backup-" + Guid.NewGuid().ToString("N"));
            const string newMaster = "restored-test-master-password";
            using (var destination = new Workspace(target))
            {
                var restore = new Api(destination);
                var preview = await restore.Call("preview-backup", JsonSerializer.SerializeToElement(new { path, password = master }));
                var id = JsonSerializer.SerializeToElement(preview).GetProperty("id").GetString();
                await restore.Call("restore-backup", JsonSerializer.SerializeToElement(new { id, password = newMaster, confirmed = true }));
            }
            using var reopened = new Workspace(target);
            var api = new Api(reopened);
            var view = await api.Call("unlock", JsonSerializer.SerializeToElement(new { password = newMaster }));
            return JsonSerializer.SerializeToElement(view, DataJson.Options).GetProperty("servers").EnumerateArray()
                .Single().GetProperty("name").GetString()!;
        }

        await client.Call("team-select", new { id = "local" });
        await client.Call("save-server", new { server = new Server { Name = "Local backup only", Host = "192.0.2.12" } });
        await SetPlan("local", hours: 24);
        await client.Call("team-select", new { id = team });
        check(client.Workspace.Clone().Settings.BackupDirectory == "", "a new team has its own unconfigured backup plan");
        await SetPlan(team, hours: 72);
        client.Workspace.AutomaticBackups();
        var teamPath = client.Workspace.Clone().Settings.LastBackupPath;
        await client.Call("team-select", new { id = "local" });
        var localPlan = client.Workspace.Clone().Settings;
        var localPath = localPlan.LastBackupPath;
        check(localPlan.BackupHours == 24 && localPlan.LastAutomaticBackup > 0
            && localPath != teamPath && Directory.GetFiles(directory).Length == 2
            && await RestoredServer(teamPath) == "Shared fixture"
            && await RestoredServer(localPath) == "Local backup only",
            "both active plans produce independent restorable files under the master passphrase in one directory");

        var manual = Path.Combine(root, "manual-local.itbackup");
        await client.Call("backup", new { path = manual, backupContext = "local" });
        check(client.Workspace.Clone().Settings.LastAutomaticBackup == localPlan.LastAutomaticBackup,
            "manual backup does not postpone scheduled backups");
        client.Workspace.Lock(); client.Workspace.Unlock(master, false);
        check(client.Workspace.Clone().Settings.LastBackupPath == manual, "local backup history survives encrypted reopen");
        await client.Call("team-select", new { id = team });
        check(client.Workspace.Clone().Settings.LastBackupPath == teamPath && client.Workspace.Clone().Settings.BackupHours == 72,
            "shared backup status survives encrypted reopen independently of manual local backup");
        await SetPlan(team);
        client.Workspace.AutomaticBackups();
        check(!File.Exists(teamPath) && File.Exists(localPath) && File.Exists(manual) && Directory.GetFiles(directory).Length == 2
            && await RestoredServer(client.Workspace.Clone().Settings.LastBackupPath) == "Shared fixture",
            "retention one rotates only this team's previous automatic file and keeps the local recovery");

        // Old device-wide timestamps and filenames cannot distinguish local from team exports.
        var old = Storage(client.Workspace, master);
        old.Local.Settings.TabLabels = [new TabLabel(old.Local.Servers.Single().Id, "SSH", 1, "Local", "")];
        old.Local.Settings.BackupPassphrase = "legacy-schedule-passphrase";
        old.Teams.Single().BackupSettings = null;
        old.MigrateBackupSettings();
        var migrated = old.Teams.Single().BackupSettings!;
        check(migrated.TabLabels is null, "backup settings migration cannot copy local tab preferences to another profile");
        check(old.Local.Settings.LastBackupPath == "" && migrated.LastBackup == 0 && migrated.BackupDirectory == directory
            && migrated.BackupPassphrase.Length == 0 && old.Local.Settings.BackupPassphrase.Length == 0
            && !ReferenceEquals(migrated, old.Local.Settings),
            "legacy shared schedules get separate plans and ambiguous successes become due");

        var lastGood = client.Workspace.Clone().Settings.LastBackupPath;
        var goodBytes = File.ReadAllBytes(lastGood);
        var blocked = Path.Combine(root, "blocked-backup-target");
        File.WriteAllText(blocked, "file where a directory is needed");
        await SetPlan(team, blocked);
        client.Workspace.AutomaticBackups();
        async Task<string> Error() => (await client.Call("status", new { })).GetProperty("backupError").GetString()!;
        var teamName = client.Snapshot().GetProperty("context").GetProperty("name").GetString()!;
        check((await Error()).StartsWith(teamName + " · ", StringComparison.Ordinal)
            && client.Workspace.Clone().Settings.LastBackupPath == lastGood && goodBytes.AsSpan().SequenceEqual(File.ReadAllBytes(lastGood)),
            "a regular file blocking the backup destination names the failing team and preserves its last successful bytes");
        await client.Call("team-select", new { id = "local" });
        check(await Error() == "" && client.Workspace.Clone().Settings.LastBackupPath == manual, "team failure leaves local backup status intact");
        await client.Call("team-select", new { id = team });
        File.Delete(blocked);
        await client.Call("retry-backup", new { });
        var retried = client.Workspace.Clone().Settings.LastBackupPath;
        check(await Error() == "" && Path.GetDirectoryName(retried) == blocked && await RestoredServer(retried) == "Shared fixture",
            "retry after removing the obstacle clears the error and produces a fully restorable backup");

        var blockedAgain = Path.Combine(root, "blocked-again");
        File.WriteAllText(blockedAgain, "blocked");
        await SetPlan(team, blockedAgain);
        client.Workspace.AutomaticBackups();
        await SetPlan(team, "");
        check(await Error() == "" && File.Exists(retried), "disabling a failed plan clears its warning immediately");
        await SetPlan(team, blockedAgain);
        client.Workspace.AutomaticBackups();
        check((await Error()).Length > 0, "re-enabled blocked plan records its failure");
        await SetPlan(team);
        check(await Error() == "", "correcting the target immediately removes the old error");
        client.Workspace.AutomaticBackups();
        var corrected = client.Workspace.Clone().Settings.LastBackupPath;
        check(Path.GetDirectoryName(corrected) == directory && corrected != lastGood && await RestoredServer(corrected) == "Shared fixture",
            "new backup configuration runs on the next tick without waiting for the failed plan's backoff");
    }
    static async Task<string> Invite(Fixture owner, string name, string recipient, string role)
    {
        await owner.Edit("team-invite", new { name, recipient, role, hours = 24, confirmed = true });
        var invitation = owner.Snapshot().GetProperty("context").GetProperty("invitations").EnumerateArray().Single(i => i.GetProperty("recipient").GetString() == recipient);
        return (await owner.Call("team-invitation-code", new { id = invitation.GetProperty("id").GetGuid() })).GetString()!;
    }
    sealed class Fixture : IDisposable
    {
        public Workspace Workspace { get; }
        readonly Broker broker;
        readonly Api api;
        bool disposed;
        public int ContextChanges { get; private set; }
        public Fixture(string directory, string helper, string master)
        {
            Workspace = new(directory); Workspace.ConfigureTeamCrypto(helper); Workspace.Unlock(master, true);
            broker = new(Workspace); api = new(Workspace) { Broker = broker };
            Workspace.Locked = () => { broker.RevokeAll(); api.ClearPreviews(); };
            Workspace.ContextChanged = () => { ContextChanges++; broker.RevokeAll(); api.ClearPreviews(); };
        }
        public JsonElement Snapshot() => JsonSerializer.SerializeToElement(Workspace.Snapshot(), DataJson.Options);
        public async Task<JsonElement> Call(string method, object args) => JsonSerializer.SerializeToElement(
            await api.Call(method, JsonSerializer.SerializeToElement(args, DataJson.Options)), DataJson.Options);
        public Task<JsonElement> Edit(string method, object args)
        {
            var payload = JsonSerializer.Deserialize<Dictionary<string, JsonElement>>(DataJson.Write(args), DataJson.Options)!;
            var context = Snapshot().GetProperty("context");
            payload["contextId"] = context.GetProperty("id").Clone(); payload["baseRevision"] = context.GetProperty("revision").Clone();
            return Call(method, payload);
        }
        public void Dispose() { if (disposed) return; disposed = true; broker.Dispose(); Workspace.Dispose(); }
    }
}
