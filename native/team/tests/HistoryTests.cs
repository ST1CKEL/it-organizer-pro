using Organizer;
using Organizer.Team;

static partial class NativeTeamTests
{
    static async Task VerifyHistory(string address, string service, string root, string helper, string master, Action<bool, string> check)
    {
        using var owner = new Fixture(Path.Combine(root, "history-owner"), helper, master);
        using var reader = new Fixture(Path.Combine(root, "history-reader"), helper, master);
        await owner.Call("save-server", new { server = new Server { Name = "Original", Host = "192.0.2.1" } });
        var id = (await owner.Call("team-prepare", new { })).GetProperty("id").GetString()!;
        await owner.Call("team-create", new { profileId = id, address, name = "History", memberName = "Owner",
            bootstrap = File.ReadAllText(Path.Combine(service, "bootstrap.token")), shareLocal = true, confirmed = true });
        await owner.Call("team-select", new { id });
        await owner.Edit("save-server", new { server = new Server { Name = "After", Host = "192.0.2.2" } });
        var entry = await reader.Call("team-prepare", new { });
        var invitation = await Invite(owner, "Reader", entry.GetProperty("recipient").GetString()!, "reader");
        await reader.Call("team-join", new { profileId = entry.GetProperty("id"), invitation });
        await reader.Call("team-select", new { id = entry.GetProperty("id") });
        await owner.Call("team-refresh", new { });
        var history = await owner.Call("team-history", new { });
        var entries = history.GetProperty("entries");
        check(entries.GetArrayLength() == 4 && entries[0].GetProperty("action").GetString() == "join"
            && !history.GetRawText().Contains("ciphertext") && !history.GetRawText().Contains("192.0.2."), "history returns metadata only");
        check((await reader.Call("team-history", new { })).GetProperty("entries").GetArrayLength() == 1, "history excludes pre-membership revisions");
        try { await reader.Edit("team-restore-revision", new { revision = 1, confirmed = true }); throw new Exception("Reader restored revision"); }
        catch (TeamFailure e) when (e.Code == "ROLE_REQUIRED") { check(true, "read-only members cannot restore"); }
        try { await owner.Edit("team-restore-revision", new { revision = 1, confirmed = false }); throw new Exception("Unconfirmed restore"); }
        catch (InvalidOperationException) { check(true, "restore requires explicit confirmation"); }
        try { await owner.Call("team-restore-revision", new { contextId = id, baseRevision = 3, revision = 1, confirmed = true }); throw new Exception("Stale restore"); }
        catch (TeamFailure e) when (e.Code == "REVISION_CONFLICT") { check(true, "restoring against stale membership fails"); }
        using var protocol = new TeamClient(address);
        var original = Storage(owner.Workspace, master).Teams.Single();
        var joined = Storage(reader.Workspace, master).Teams.Single();
        try { await protocol.Archive(joined.TeamId, joined.Token, 1); throw new Exception("Reader read archive"); }
        catch (TeamFailure e) when (e.Code == "ROLE_REQUIRED") { check(true, "archive export requires administration on service"); }
        var first = await protocol.Archive(original.TeamId, original.Token, 1);
        await owner.Edit("team-restore-revision", new { revision = 1, confirmed = true });
        await reader.Call("team-refresh", new { });
        var current = await protocol.Get(original.TeamId, original.Token);
        check(current.Revision == 5 && !first.Ciphertext.SequenceEqual(current.Ciphertext)
            && reader.Workspace.Clone().Servers.Single().Name == "Original", "restore re-encrypts for current membership and creates a new revision");
        var restored = (await protocol.History(original.TeamId, original.Token)).Entries[0];
        check(restored.Action == "restore" && restored.RestoredFrom == 1, "history records source revision");
        await owner.Edit("team-revoke-member", new { id = joined.MemberId, confirmed = true });
        await owner.Edit("team-restore-revision", new { revision = 4, confirmed = true });
        current = await protocol.Get(original.TeamId, original.Token);
        check(current.Revision == 7 && current.Members.Single().Id == original.MemberId, "restore never reinstates revoked memberships");
        try { await new AgeCrypto(helper).Decrypt(joined.Identity, current.Ciphertext); throw new Exception("Former identity could decrypt restored revision"); }
        catch (InvalidOperationException e) when (e.Message.Contains("Verschlüsselung fehlgeschlagen"))
        { check(true, "restored envelope excludes former recipients"); }
        try { await protocol.History(joined.TeamId, joined.Token); throw new Exception("Former member accessed history"); }
        catch (TeamFailure e) when (e.Code == "ACCESS_DENIED") { check(true, "revocation closes history access"); }
        for (long revision = 7; revision < 16; revision++)
            await protocol.Write(original.TeamId, original.Token, revision, new(Guid.NewGuid(), current.Ciphertext));
        check((await protocol.History(original.TeamId, original.Token)).Entries.Length == 13
            && Directory.GetFiles(service, $"team-{original.TeamId:N}.json.age-*").Length == 12, "server rotates encrypted archives");
        try { await protocol.Archive(original.TeamId, original.Token, 1); throw new Exception("Expired revision"); }
        catch (TeamFailure e) when (e.Code == "REVISION_UNAVAILABLE") { check(true, "expired history cannot be downloaded"); }
        await File.WriteAllBytesAsync(Path.Combine(service, $"team-{original.TeamId:N}.json.age-15"), [1, 2, 3]);
        try { await protocol.Archive(original.TeamId, original.Token, 15); throw new Exception("Tampered revision"); }
        catch (TeamFailure e) when (e.Status == 500) { check(true, "archive integrity is checked before export"); }
    }
}
