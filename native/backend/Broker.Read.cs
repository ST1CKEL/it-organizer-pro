using System.Globalization;
using System.Text.Json;

namespace Organizer;

// The set is frozen at confirmation. Newly added servers never inherit a grant.
internal sealed record ReadAccess(string Project, string Target, HashSet<string> ServerIds, bool ConfirmEach);

public sealed partial class Broker
{
    static readonly Dictionary<string, string> ReadScopes = new()
    {
        ["server_search"] = "search",
        ["open_maintenance"] = "maintenance",
        ["expiring_certificates"] = "certificates",
        ["compare_servers"] = "compare",
        ["draft_documentation"] = "documentation",
        ["approved_logs"] = "logs",
    };

    static string AuditLabel(GrantRecord g)
    {
        if (g.Read is not { } read) return g.Label;
        return $"{g.Label} · {read.Target} · {string.Join(", ", g.Scopes)}";
    }

    public async Task<object> GrantRead(JsonElement args)
    {
        if (!Api.B(args, "confirmed"))
            throw new InvalidOperationException("Den ausgewählten Lesezugriff ausdrücklich bestätigen.");
        var scopes = Api.D<string[]>(args, "scopes");
        if (scopes.Length is < 1 or > 6 || scopes.Distinct().Count() != scopes.Length || scopes.Any(x => !ReadScopes.ContainsValue(x)))
            throw new InvalidDataException("Mindestens ein gültiges Leserecht wählen.");
        var generation = workspace.Generation;
        workspace.DemandOnlineRead();
        await workspace.VerifyTeamAccess();
        return CreateGrant(args, Api.S(args, "serverId"), scopes, generation);
    }

    static ReadAccess BindReadAccess(JsonElement args, WorkspaceData data, string[] scopes)
    {
        var id = Api.S(args, "serverId");
        var project = Api.S(args, "project");
        if ((id.Length == 0) == (project.Length == 0))
            throw new InvalidDataException("Entweder einen Server oder einen Kunden auswählen.");
        var selected = data.Servers.Where(s => !s.Archived && (id.Length > 0 ? s.Id == id : s.Project == project)).ToArray();
        var ids = selected.Select(s => s.Id).ToHashSet(StringComparer.Ordinal);
        // Bind the desktop selection as well as the live customer membership.
        if (ids.Count == 0 || !ids.SetEquals(Api.D<string[]>(args, "serverIds")))
            throw new InvalidOperationException("Die Serverauswahl hat sich geändert. Freigabe erneut prüfen.");
        if (scopes.Contains("compare") && ids.Count < 2)
            throw new InvalidOperationException("Ein Vergleich benötigt mindestens zwei Server.");
        var target = id.Length > 0 ? selected[0].Name : $"Kunde {project} ({ids.Count})";
        var access = new ReadAccess(selected[0].Project, target, ids,
            !args.TryGetProperty("confirmEach", out var each) || each.ValueKind != JsonValueKind.False);
        var label = Api.S(args, "label");
        if (label.Length + target.Length + string.Join(", ", scopes).Length + 6 > 200 || label.Any(char.IsControl) || target.Any(char.IsControl))
            throw new InvalidDataException("Für das Protokoll einen kürzeren, einzeiligen Namen wählen.");
        return access;
    }

    static IEnumerable<object> ReadTools(GrantRecord grant)
    {
        var text = new { type = "string", minLength = 1, maxLength = 100 };
        string[] serverId = grant.Read!.ServerIds.Count == 1 ? [] : ["serverId"];
        var offset = new { type = "integer", minimum = 0 };
        object Tool(string name, string description, object properties, params string[] required) => new
        {
            name, description,
            inputSchema = new { type = "object", properties, required, additionalProperties = false },
        };
        foreach (var scope in grant.Scopes)
            yield return scope switch
            {
                "search" => Tool("server_search", "Freigegebene Server nach Kunde (customer) oder Name (query) suchen. 50 Treffer pro Seite.", new { customer = text, query = text, offset }),
                "maintenance" => Tool("open_maintenance", "Offene Wartungstermine in der Freigabe. 50 Treffer pro Seite.", new { serverId = text, offset }),
                "certificates" => Tool("expiring_certificates", "Dokumentierte Zertifikatsabläufe einschließlich überfälliger Termine. Standard 30 Tage.", new { serverId = text, offset, days = new { type = "integer", minimum = 0, maximum = 365 } }),
                "compare" => Tool("compare_servers", "Zwei freigegebene Server anhand ihrer Betriebsdaten vergleichen.", new { leftId = text, rightId = text }, "leftId", "rightId"),
                "documentation" => Tool("draft_documentation", "Dokumentationsentwurf aus Betriebsdaten erstellen. Keine Speicherung.", new { serverId = text }, serverId),
                "logs" => Tool("approved_logs", "Bis zu 20 lokale, strukturierte Zugriffsereignisse nach Einzelbestätigung. Keine Befehle oder Ausgaben.", new { serverId = text }, serverId),
                _ => throw new InvalidOperationException("Ungültiges Leserecht."),
            };
    }

    static InvalidOperationException Unavailable() => new("Werkzeug oder Server ist nicht freigegeben.");

    static object ReadProjection(WorkspaceData data, ReadAccess access, string scope, JsonElement args)
    {
        string[] fields = scope switch
        {
            "search" => ["customer", "query", "offset"],
            "maintenance" => ["serverId", "offset"],
            "certificates" => ["serverId", "offset", "days"],
            "compare" => ["leftId", "rightId"],
            _ => ["serverId"],
        };
        var seen = new HashSet<string>();
        if (args.ValueKind != JsonValueKind.Object || args.EnumerateObject().Any(p => !fields.Contains(p.Name) || !seen.Add(p.Name)
            || (p.Name is "days" or "offset" ? p.Value.ValueKind != JsonValueKind.Number || !p.Value.TryGetInt32(out var value)
                || value < 0 || (p.Name == "days" && value > 365) : p.Value.ValueKind != JsonValueKind.String
                || p.Value.GetString() is not { Length: > 0 and <= 100 })))
            throw new InvalidDataException("Ungültige Parameter der Leseanfrage.");
        var offset = args.TryGetProperty("offset", out var page) ? page.GetInt32() : 0;
        var servers = data.Servers.Where(s => !s.Archived && s.Project == access.Project && access.ServerIds.Contains(s.Id)).ToArray();
        Server Find(string field) => field == "serverId" && !seen.Contains(field) && access.ServerIds.Count == 1 && servers.Length == 1
            ? servers[0] : servers.SingleOrDefault(s => s.Id == Api.S(args, field)) ?? throw Unavailable();
        // Keep the projection closed. Never serialize server records, notes, URLs, credentials, clients or command hashes.
        static string Detail(string? value) => value is { Length: <= 100 } && value.All(c => char.IsLetterOrDigit(c)
            || " _-.,()/+".Contains(c)) ? value : "";
        static object Page<T>(IEnumerable<T> rows, int offset)
        {
            var page = rows.Skip(offset).Take(51).ToArray();
            return new { items = page.Take(50).ToArray(), nextOffset = page.Length > 50 ? offset + 50 : (int?)null };
        }
        switch (scope)
        {
            case "search":
                var customer = Api.S(args, "customer");
                var query = Api.S(args, "query");
                return Page(servers.Where(s => s.Project.Contains(customer, StringComparison.OrdinalIgnoreCase)
                    && s.Name.Contains(query, StringComparison.OrdinalIgnoreCase))
                    .Select(s => new { s.Id, s.Name, customer = s.Project, s.Protocol }), offset);
            case "maintenance":
            case "certificates":
                var certs = scope == "certificates";
                var today = DateOnly.FromDateTime(DateTime.Today);
                var until = today.AddDays(args.TryGetProperty("days", out var days) ? days.GetInt32() : 30);
                var targets = seen.Contains("serverId") ? [Find("serverId")] : servers;
                return Page(from s in targets
                    from r in s.Reminders
                    where !r.Done && r.Kind == (certs ? "certificate" : "maintenance")
                    let due = DateOnly.ParseExact(r.Due, "yyyy-MM-dd", CultureInfo.InvariantCulture)
                    where !certs || due <= until
                    orderby due, s.Name
                    select new { serverId = s.Id, s.Name, r.Kind, r.Due, overdue = due < today, r.RepeatDays }, offset);
            case "compare":
                var left = Find("leftId"); var right = Find("rightId");
                if (left.Id == right.Id) throw new InvalidDataException("Zwei unterschiedliche Server angeben.");
                static Dictionary<string, string> Facts(Server s) => new()
                {
                    ["protocol"] = s.Protocol, ["port"] = s.Port.ToString(CultureInfo.InvariantCulture),
                    ["os"] = Detail(s.Os), ["role"] = Detail(s.Role), ["environment"] = Detail(s.Environment),
                };
                var a = Facts(left); var b = Facts(right);
                return new { left = left.Name, right = right.Name,
                    differences = a.Keys.Where(key => a[key] != b[key]).Select(key => new { field = key, left = a[key], right = b[key] }).ToArray() };
            case "documentation":
                var server = Find("serverId");
                var draft = $"# {Detail(server.Name)}\n\nKunde · {Detail(server.Project)}\n\nUmgebung · {Detail(server.Environment)}\n\n"
                    + $"System · {Detail(server.Os)}\n\nRolle · {Detail(server.Role)}\n\nVerbindung · {server.Protocol} (Port {server.Port})";
                return new { server.Id, draft };
            case "logs":
                var target = Find("serverId");
                var entries = data.Audit.Where(e => e.ServerId == target.Id
                    && e.Action is "connection_test" or "diagnostics" or "git_status" or "request_change" or "grant"
                    && e.Result is "started" or "completed" or "failed" or "created" or "revoked")
                    .Take(20).Select(e => new { e.Time, e.Action, e.Result }).ToArray();
                return new { target.Id, target.Name, entries };
            default: throw Unavailable();
        }
    }

    async Task<object> CallRead(GrantRecord grant, ReadAccess access, string name, JsonElement args)
    {
        var action = "read_denied";
        try
        {
            if (!ReadScopes.TryGetValue(name, out var scope) || !grant.Scopes.Contains(scope)) throw Unavailable();
            action = name;
            async Task<object> Project()
            {
                if (!Active(grant)) throw Unavailable();
                workspace.DemandOnlineRead();
                await workspace.VerifyTeamAccess();
                return workspace.Read(data => Active(grant) ? ReadProjection(data, access, scope, args) : throw Unavailable());
            }
            var result = await Project();
            if (scope == "logs" || access.ConfirmEach)
            {
                if (pending.Count >= 10) throw new InvalidOperationException("Zu viele offene Bestätigungen.");
                var id = Guid.NewGuid().ToString("N");
                var decision = new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously);
                var display = name + "\n\n" + JsonSerializer.Serialize(result, new JsonSerializerOptions(Json.Options) { WriteIndented = true });
                var expires = Math.Min(grant.Expires, DateTimeOffset.UtcNow.ToUnixTimeSeconds() + 120);
                pending[id] = new(id, grant.Id, grant.ServerId, grant.Label, display, expires, decision, "read");
                try
                {
                    if (!Active(grant) || !await decision.Task.WaitAsync(TimeSpan.FromSeconds(120), lifetime.Token))
                        throw new InvalidOperationException("Lesezugriff abgelehnt.");
                }
                finally { pending.TryRemove(id, out _); }
                var refreshed = await Project();
                if (Json.Write(result) != Json.Write(refreshed))
                    throw new InvalidOperationException("Daten wurden geändert. Leseanfrage erneut stellen.");
            }
            if (!Active(grant)) throw Unavailable();
            workspace.Audit(grant.ServerId, AuditLabel(grant), action, "completed", generation: grant.Generation);
            if (!Active(grant)) throw Unavailable();
            return result;
        }
        catch (Exception exception)
        {
            // A failed team refresh may include local paths or server names in validation errors.
            // Only return a fixed message to the external client.
            try
            {
                if (Active(grant)) workspace.Audit(grant.ServerId, AuditLabel(grant), action, "denied", generation: grant.Generation);
            }
            catch { throw Unavailable(); }
            throw new InvalidOperationException("Leseanfrage abgelehnt, nicht freigegeben oder nicht mehr aktuell.", exception);
        }
    }
}
