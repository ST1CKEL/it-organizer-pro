using System.Text.Json;
using Organizer;
using Organizer.Team;

static partial class NativeTeamTests
{
    static async Task VerifySupportInventory(string address, string bootstrap, string root, string helper, string master, Action<bool, string> check)
    {
        using var owner = new Fixture(Path.Combine(root, "inventory-admin"), helper, master);
        using var reader = new Fixture(Path.Combine(root, "inventory-reader"), helper, master);
        var note = new Note { Title = "Handbuch", Text = "Freigegebene Anleitung" };
        var privateNote = new Note { Title = "Private Notiz", Text = "internal-note" };
        var source = new Server { Name = "Inventartest", Host = "192.0.2.77", User = "internal-login",
            Owner = "internal-owner", Os = "Linux", Project = "internal-collection", Services = ["internal-service"],
            Notes = [note, privateNote], Repositories = [new() { Name = "internal-repository" }],
            Vnc = new(), GuacamoleUrl = "https://internal-desktop.example.org/guacamole/",
            Reminders = [new() { Title = "internal-reminder" }] };
        var serverId = (await owner.Call("save-server", new { server = source })).GetString()!;
        await owner.Call("save-server", new { server = new Server { Name = "internal-server", Host = "192.0.2.99" } });
        await owner.Call("generate-key", new { serverId, name = "internal-key" });
        await owner.Call("save-credential", new { credential = new Credential { ServerId = serverId, Name = "internal-credential", Secret = "internal-password" } });
        var attachment = Path.Combine(root, "internal-document");
        await File.WriteAllTextAsync(attachment, "internal-attachment");
        await owner.Call("attach", new { serverId, noteId = note.Id, path = attachment });

        var profile = await owner.Call("team-prepare", new { });
        var profileId = profile.GetProperty("id").GetString()!;
        var inventory = new Workspace.InventorySelection([serverId], ["os"], new() { [serverId] = [note.Id] });
        Task<JsonElement> Preview(Workspace.InventorySelection selection) => owner.Call("team-preview-inventory", new { profileId, inventory = selection });
        Task<JsonElement> Create(string digest, bool confirmed, bool shareLocal = false, string? token = null) => owner.Call("team-create",
            new { profileId, name = "Support", memberName = "Admin", address, bootstrap = token ?? bootstrap, confirmed, inventory, inventoryDigest = digest, shareLocal });
        async Task Rejected(Func<Task> action, string message)
        {
            try { await action(); throw new Exception("Unexpected acceptance: " + message); }
            catch (Exception e) when (e is InvalidOperationException or InvalidDataException) { check(true, message); }
        }
        await Rejected(() => Preview(inventory with { Fields = ["credentials"] }), "unknown inventory fields are rejected before sharing");
        await Rejected(() => Preview(inventory with { Notes = new() { [serverId] = ["missing"] } }), "missing selected inventory notes require review");
        await Rejected(() => Preview(inventory with { Servers = [] }), "empty inventory selection is rejected");
        var profiles = await Preview(inventory with { Fields = ["project", "user", "vnc", "guacamoleUrl", "reminders"] });
        var profileServer = profiles.GetProperty("servers")[0];
        check(profileServer.GetProperty("project").GetString() == source.Project && profileServer.GetProperty("user").GetString() == source.User
            && profileServer.GetProperty("guacamoleUrl").GetString() == source.GuacamoleUrl && profileServer.GetProperty("vnc").GetProperty("credentialId").GetString() == ""
            && profileServer.GetProperty("reminders").GetArrayLength() == 1 && !profiles.GetRawText().Contains("internal-password")
            && !profiles.GetRawText().Contains("internal-key") && !profiles.GetRawText().Contains("internal-server"),
            "optional group connection profiles and schedules stay within the selected inventory and omit credentials");
        var preview = await Preview(inventory);
        var projected = preview.GetProperty("servers").EnumerateArray().Single();
        check(projected.GetProperty("os").GetString() == "Linux" && projected.GetProperty("notes")[0].GetProperty("text").GetString() == note.Text
            && !preview.GetRawText().Contains("internal-"), "preview shows selected field values and note text, omits private fields and other servers");
        var digest = preview.GetProperty("digest").GetString()!;
        await Rejected(() => Create(digest, false), "even a reviewed inventory requires explicit confirmation");
        await Rejected(() => Create(digest, true, true), "full and selective sharing cannot be combined");
        owner.Workspace.Change(d => { d.Servers.Single(s => s.Id == serverId).Os = "FreeBSD"; return true; });
        await Rejected(() => Create(digest, true), "changing reviewed inventory data requires a fresh preview");
        preview = await Preview(inventory);
        digest = preview.GetProperty("digest").GetString()!;
        try { await Create(digest, true, token: TeamStore.NewToken()); throw new Exception("bad bootstrap accepted"); }
        catch (TeamFailure e) when (e.Code == "ACCESS_DENIED")
        {
            check(owner.Snapshot().GetProperty("context").GetProperty("profiles")[0].GetProperty("pendingInventory").GetBoolean(),
                "unconfirmed delivery preserves the reviewed encrypted inventory for retry");
        }
        await Rejected(() => Create("different", true), "retry cannot substitute different inventory for the confirmed selection");
        await Create(digest, true);
        await owner.Call("team-select", new { id = profileId });
        var readerProfile = await reader.Call("team-prepare", new { });
        await reader.Call("team-join", new { profileId = readerProfile.GetProperty("id"),
            invitation = await Invite(owner, "Support", readerProfile.GetProperty("recipient").GetString()!, "reader") });
        await reader.Call("team-select", new { id = readerProfile.GetProperty("id") });
        var result = reader.Workspace.Clone();
        var received = result.Servers.Single();
        check(received.Id == serverId && received.Name == source.Name && received.Host == source.Host && received.Os == "FreeBSD"
            && received.Notes.Single().Id == note.Id && received.Notes[0].Text == note.Text
            && received.Notes[0].Attachments.Count == 0 && received.Vnc is null && received.GuacamoleUrl is null && received.Repositories.Count == 0
            && result.Attachments.Count == 0 && result.Keys.Count == 0 && result.PrivateKeys.Count == 0 && result.Credentials.Count == 0
            && !Json.Write(result).Contains("internal-"), "independent reader decrypts only reviewed inventory fields and explicitly selected notes");
        await owner.Call("team-select", new { id = "local" });
        var local = owner.Workspace.Clone();
        check(local.Credentials.Single().Secret == "internal-password" && local.PrivateKeys.Count == 1 && local.Servers.Count == 2
            && local.Attachments.Count == 1, "separate inventory leaves the full local source intact");
    }
}
