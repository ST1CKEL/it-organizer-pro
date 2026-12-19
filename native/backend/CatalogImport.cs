using System.Collections.Concurrent;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
namespace Organizer;

// This DTO deliberately has no credentials, private keys, host pins, attachments or commands.
public sealed class CatalogBatch
{
    public List<CatalogServer> Servers { get; set; } = [];
    public List<CatalogKey> Keys { get; set; } = [];
}
public sealed class CatalogKey
{
    public string Id { get; set; } = "";
    public string Name { get; set; } = "";
    public string PublicKey { get; set; } = "";
}
public sealed class CatalogServer
{
    public string Id { get; set; } = "";
    public string? Name { get; set; }
    public string? Host { get; set; }
    public int? Port { get; set; }
    public string? User { get; set; }
    public string? Protocol { get; set; }
    public string? Project { get; set; }
    public string? Environment { get; set; }
    public string? Os { get; set; }
    public string? Role { get; set; }
    public string? Purpose { get; set; }
    public string? Owner { get; set; }
    public string? Network { get; set; }
    public string? KeyId { get; set; }
    public List<string>? Services { get; set; }
    public List<CatalogNote> Notes { get; set; } = [];
}
public sealed class CatalogNote
{
    public string Id { get; set; } = "";
    public string Title { get; set; } = "";
    public string Text { get; set; } = "";
    public string Source { get; set; } = "MCP-Bestandsimport";
}
public sealed record CatalogPlan(string GrantId, int Generation, long Expires, string Revision,
    CatalogBatch Batch, string Display);

public sealed class CatalogImport(Workspace workspace)
{
    readonly ConcurrentDictionary<string, CatalogPlan> previews = new();
    public void Clear() => previews.Clear();
    public void Expire()
    {
        foreach (var p in previews.Where(p => p.Value.Expires <= Environment.TickCount64))
            previews.TryRemove(p.Key, out _);
    }
    public void Revoke(string grantId)
    {
        foreach (var entry in previews.Where(p => p.Value.GrantId == grantId))
            previews.TryRemove(entry.Key, out _);
    }
    public static string Revision(WorkspaceData d) =>
        Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(Json.Write(new { d.Servers, d.Keys }))));
    static object Metadata(Server s) => new
    {
        s.Id,
        s.Name,
        s.Host,
        s.Port,
        s.User,
        s.Protocol,
        s.Project,
        s.Environment,
        s.Os,
        s.Role,
        s.Purpose,
        s.Owner,
        s.Network,
        s.KeyId,
        s.Services,
        s.Archived,
        s.Evidence,
        s.Source,
        notes = s.Notes.Select(n => new { n.Id, n.Title, n.Text, n.Source, n.Archived }),
    };
    public object Preview(GrantRecord grant, JsonElement args)
    {
        var input = args.GetProperty("batch");
        if (Encoding.UTF8.GetByteCount(input.GetRawText()) > 60000)
            throw new InvalidDataException("Import höchstens 60 KB; Bestand in kleinere Pakete aufteilen.");
        var batch = Json.Read<CatalogBatch>(input.GetRawText());
        Expire();
        if (previews.Count >= 20) throw new InvalidOperationException("Zu viele Importvorschauen.");
        var current = workspace.Clone();
        var draft = Json.Clone(current);
        var changes = Merge(draft, batch);
        Validation.Check(draft);
        var display = JsonSerializer.Serialize(changes, new JsonSerializerOptions(Json.Options) { WriteIndented = true });
        if (Encoding.UTF8.GetByteCount(display) > 80000)
            throw new InvalidDataException("Vorschau zu groß; weniger Server oder Notizen auf einmal importieren.");
        var id = Guid.NewGuid().ToString("N");
        previews[id] = new(grant.Id, grant.Generation, Environment.TickCount64 + 300000,
            Revision(current), batch, display);
        // "changes" contains existing server data. Only the native approval dialog
        // may see the diff, even when the caller supplied a matching ID.
        return new { previewId = id, expiresInSeconds = 300 };
    }
    public CatalogPlan Take(GrantRecord grant, string id)
    {
        if (!previews.TryGetValue(id, out var plan) || plan.GrantId != grant.Id)
            throw new InvalidOperationException("Importvorschau gehört nicht zu dieser Freigabe.");
        if (!previews.TryRemove(id, out plan) || plan.Generation != grant.Generation
            || plan.Expires <= Environment.TickCount64)
            throw new InvalidOperationException("Importvorschau ist abgelaufen oder bereits verwendet.");
        return plan;
    }
    public List<string> Apply(CatalogPlan plan, Func<bool> authorized) => workspace.Change(d =>
    {
        if (!authorized() || workspace.Generation != plan.Generation)
            throw new InvalidOperationException("Freigabe wurde widerrufen.");
        if (Revision(d) != plan.Revision)
            throw new InvalidOperationException("Bestand wurde geändert. Neue Importvorschau erforderlich.");
        var changed = new List<string>();
        Merge(d, plan.Batch, changed);
        d.Audit.Add(new(DateTimeOffset.UtcNow.ToUnixTimeSeconds(), "", "MCP-Bestandsimport",
            "catalog_apply_import", "completed", Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(plan.Display)))));
        if (d.Audit.Count > 20000) d.Audit.RemoveRange(0, d.Audit.Count - 20000);
        return changed;
    });
    static object Merge(WorkspaceData d, CatalogBatch batch, List<string>? changed = null)
    {
        if (batch.Servers is null || batch.Keys is null || batch.Servers.Count > 100 || batch.Keys.Count > 100)
            throw new InvalidDataException("Höchstens 100 Server und 100 öffentliche Schlüssel pro Import.");
        static void Unique(IEnumerable<string> ids)
        {
            var list = ids.ToList();
            if (list.Any(id => string.IsNullOrWhiteSpace(id) || id.Length > 100)
                || list.Distinct(StringComparer.OrdinalIgnoreCase).Count() != list.Count)
                throw new InvalidDataException("Eindeutige, stabile IDs sind für Importdaten erforderlich.");
        }
        Unique(batch.Keys.Select(k => k.Id));
        Unique(batch.Servers.Select(s => s.Id));
        var keyMap = new Dictionary<string, string>();
        var keyChanges = new List<object>();
        foreach (var k in batch.Keys)
        {
            Validation.Text(k.Name, 200, "Schlüsselname", true);
            Validation.Text(k.PublicKey, 32768, "Öffentlicher Schlüssel", true);
            if (!k.PublicKey.StartsWith("ssh-", StringComparison.Ordinal)
                && !k.PublicKey.StartsWith("ecdsa-", StringComparison.Ordinal))
                throw new InvalidDataException("Nur öffentliche SSH-Schlüssel sind für den MCP-Import erlaubt.");
            var derived = Keys.Public(k.PublicKey, k.Name);
            var byId = d.Keys.SingleOrDefault(x => x.Id == k.Id);
            var matches = d.Keys.Where(x => x.Fingerprint == derived.Fingerprint).ToList();
            if (matches.Count > 1 || (byId is not null && byId.Fingerprint != derived.Fingerprint))
                throw new InvalidDataException("Schlüssel-ID oder Fingerprint ist mehrdeutig.");
            var existing = byId ?? matches.SingleOrDefault();
            if (existing?.Archived == true) throw new InvalidDataException("Archivierten Schlüssel zuerst in der App prüfen.");
            if (existing is null)
            {
                derived.Id = k.Id;
                d.Keys.Add(derived);
                existing = derived;
                keyChanges.Add(new { action = "add", key = new { existing.Id, existing.Name, existing.Fingerprint } });
            }
            keyMap[k.Id] = existing.Id;
        }
        var serverChanges = new List<object>();
        foreach (var input in batch.Servers)
        {
            if (input.Notes is null || input.Notes.Count > 100)
                throw new InvalidDataException("Höchstens 100 Notizen pro Server.");
            Unique(input.Notes.Select(n => n.Id));
            // Never infer an update target from a name or endpoint. A caller can
            // patch metadata by ID without being given the current values.
            var s = d.Servers.SingleOrDefault(s => s.Id == input.Id);
            var added = s is null;
            if (added && (d.Credentials.Any(c => c.AssignedTo(input.Id))
                || d.Servers.Any(other => other.Vnc?.GatewayId == input.Id)))
                throw new InvalidDataException("Bestehende Zuordnung zuerst in der App prüfen.");
            s ??= new Server { Id = input.Id };
            var before = Metadata(Json.Clone(s));
            if (added)
            {
                s.Host = input.Host ?? "";
                if (input.Port is { } port) s.Port = port;
                if (input.User is { } user) s.User = user;
                if (input.Protocol is { } protocol) s.Protocol = protocol;
            }
            // Reject supplied binding fields even if equal: a successful preview
            // must never confirm a guessed hostname, user or key assignment.
            else if (s.Archived || input.Host is not null || input.Port is not null || input.User is not null
                || input.Protocol is not null || input.KeyId is not null)
                throw new InvalidDataException("Archiv und Verbindungsziel nur in der App ändern.");
            if (input.Name is { } name)
            {
                if (d.Servers.Any(other => other.Id != s.Id && other.Name.Equals(name, StringComparison.OrdinalIgnoreCase)))
                    throw new InvalidDataException("Servername ist bereits vergeben.");
                s.Name = name;
            }
            Validation.Text(s.Name, 100, "Servername", true);
            Validation.Text(s.Host, 255, "Adresse", true);
            if (input.Project is { } project) s.Project = project;
            if (input.Environment is { } environment) s.Environment = environment;
            if (input.Os is { } os) s.Os = os;
            if (input.Role is { } role) s.Role = role;
            if (input.Purpose is { } purpose) s.Purpose = purpose;
            if (input.Owner is { } owner) s.Owner = owner;
            if (input.Network is { } network) s.Network = network;
            if (input.Services is { } services)
            {
                if (services.Count > 200) throw new InvalidDataException("Höchstens 200 Dienste pro Server.");
                foreach (var service in services) Validation.Text(service, 500, "Dienst", true);
                s.Services = s.Services.Concat(services).Distinct(StringComparer.OrdinalIgnoreCase).ToList();
            }
            if (input.KeyId is { } keyId)
            {
                if (keyId.Length == 0) throw new InvalidDataException("Schlüsselzuordnungen werden per Import nicht gelöscht.");
                var resolved = keyMap.GetValueOrDefault(keyId, keyId);
                if (d.PrivateKeys.ContainsKey(resolved))
                    throw new InvalidDataException("Private Schlüssel nur in der App zuordnen.");
                s.KeyId = resolved;
            }
            foreach (var note in input.Notes)
            {
                Validation.Text(note.Title, 200, "Notiztitel", true);
                Validation.Text(note.Text, 50000, "Notiz");
                Validation.Text(note.Source, 500, "Notizquelle", true);
                var existing = s.Notes.SingleOrDefault(n => n.Id == note.Id);
                if (existing?.Archived == true) throw new InvalidDataException("Archivierte Notiz zuerst in der App prüfen.");
                if (existing is null) { existing = new Note { Id = note.Id }; s.Notes.Add(existing); }
                if (existing.Title == note.Title && existing.Text == note.Text && existing.Source == note.Source) continue;
                existing.Title = note.Title; existing.Text = note.Text; existing.Source = note.Source;
                existing.Date = DateTime.Today.ToString("yyyy-MM-dd");
            }
            if (added) { s.Evidence = "suggested"; s.Source = "MCP-Bestandsimport; technische Nachweise siehe Notizen"; }
            var after = Metadata(s);
            if (added || Json.Write(before) != Json.Write(after))
            {
                changed?.Add(s.Id);
                s.History.Add(new("MCP-Bestandsimport: Metadaten und Dokumentation übernommen", DateTime.Today.ToString("yyyy-MM-dd")));
                serverChanges.Add(new { action = added ? "add" : "update", before = added ? null : before, after });
            }
            if (added) d.Servers.Add(s);
        }
        return new { keys = keyChanges, servers = serverChanges };
    }
}
