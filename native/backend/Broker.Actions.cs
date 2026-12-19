using System.Security.Cryptography;
using System.Text.Json;

namespace Organizer;

public sealed partial class Broker
{
    // Bind the desktop selection to a workspace and route, including indirect gateways.
    // The local GUI passes the binding back on launch so a team refresh between the
    // click and the actual connection cannot silently redirect it.
    static string ConnectionBinding(WorkspaceData data, Server server, string protocol, int generation)
    {
        if (server.Archived || protocol switch
            {
                "SSH" or "RDP" => server.Protocol != protocol,
                "VNC" => server.Vnc is null,
                _ => true,
            })
            throw new InvalidDataException("Aktiven Server mit gespeichertem Verbindungsprofil auswählen.");
        var gatewayId = protocol switch
        {
            "VNC" => server.Vnc?.GatewayId,
            "RDP" => server.Rdp?.GatewayId,
            _ => null,
        };
        object Endpoint(Server target) => new
        {
            target.Id, target.Name, target.Host, target.Port, target.Protocol, target.User, target.KeyId,
            fingerprint = data.Keys.FirstOrDefault(k => k.Id == target.KeyId && !k.Archived)?.Fingerprint,
            pin = data.HostPins.FirstOrDefault(p => p.Host == target.Host && p.Port == target.Port),
        };
        return Convert.ToHexString(SHA256.HashData(JsonSerializer.SerializeToUtf8Bytes(new
        {
            generation, protocol, target = Endpoint(server), server.Rdp, server.Vnc,
            gateway = string.IsNullOrEmpty(gatewayId) ? null
                : Endpoint(data.Servers.Single(s => s.Id == gatewayId && !s.Archived)),
        })));
    }

    internal static void CheckBinding(WorkspaceData data, Server server, string protocol, int generation, string expected)
    {
        if (expected.Length > 0 && expected != ConnectionBinding(data, server, protocol, generation))
            throw new InvalidOperationException("Verbindungsziel geändert. MCP-Freigabe erneut prüfen.");
    }

    async Task<object> RequestConnection(GrantRecord g, JsonElement args)
    {
        if (args.EnumerateObject().Any()) throw new InvalidDataException("Nur das freigegebene Ziel verwenden.");
        await workspace.VerifyTeamAccess();
        Server Target(WorkspaceData data)
        {
            var server = data.Servers.Single(s => s.Id == g.ServerId);
            CheckBinding(data, server, g.Protocol, workspace.Generation, g.Binding);
            return server;
        }
        var display = workspace.Read(d =>
        {
            var s = Target(d);
            var endpoint = g.Protocol == "VNC" ? $"{s.Vnc!.Host}:{s.Vnc.Port}" : $"{s.Host}:{s.Port}";
            var text = $"{g.Protocol} in der App öffnen\n{Json.Write(s.Name)} · {Json.Write(endpoint)}";
            if (g.Protocol == "VNC" && s.Vnc!.Transport == "direct")
                return text + "\nDirekte VNC-Verbindung ohne SSH-Tunnel.";
            var gatewayId = g.Protocol switch
            {
                "VNC" => s.Vnc!.GatewayId.Length == 0 ? s.Id : s.Vnc.GatewayId,
                "RDP" => s.Rdp?.GatewayId,
                _ => null,
            };
            if (string.IsNullOrEmpty(gatewayId)) return text;
            var gateway = d.Servers.Single(other => other.Id == gatewayId);
            var via = g.Protocol == "VNC" ? "SSH-Tunnel" : "RD-Gateway";
            return text + $"\n{via} über {Json.Write(gateway.Host)} · Port {gateway.Port}";
        });
        await RequestApproval(g, "connect", display, d =>
        {
            var s = Target(d);
            return new { action = "connect", serverId = s.Id, protocol = g.Protocol, mcpBinding = g.Binding, s.Host, s.Port };
        });
        return new { approved = true };
    }

    static IEnumerable<object> VaultTools()
    {
        var text = new { type = "string" };
        yield return new
        {
            name = "vault_open",
            description = "Eintrag nach Bestätigung im lokalen Passwortmanager öffnen. Keine Daten an MCP zurückgeben.",
            inputSchema = new
            {
                type = "object", properties = new { credentialId = text },
                required = new[] { "credentialId" }, additionalProperties = false,
            },
        };
        yield return new
        {
            name = "vault_save",
            description = "Nach Bestätigung Zugang anlegen oder per credentialId bearbeiten. Neu mit name und generate=true "
                + "für ein lokal erzeugtes Passwort oder mit secret. Fehlende Felder bleiben erhalten. Keine Geheimnisse zurückgeben.",
            inputSchema = new
            {
                type = "object",
                properties = new { credentialId = text, name = text, username = text, generate = new { type = "boolean" }, secret = text },
                additionalProperties = false,
            },
        };
    }

    // Hash only for detecting concurrent edits while the local confirmation is
    // displayed. This revision is never included in an approval, log or response.
    static string CredentialRevision(Credential credential)
    {
        var bytes = JsonSerializer.SerializeToUtf8Bytes(credential, Json.Options);
        try { return Convert.ToHexString(SHA256.HashData(bytes)); }
        finally { CryptographicOperations.ZeroMemory(bytes); }
    }

    async Task<object> RequestVault(GrantRecord g, string name, JsonElement args)
    {
        if (name is not ("vault_open" or "vault_save")) throw new InvalidOperationException("Werkzeug ist nicht freigegeben.");
        bool open = name == "vault_open";
        var fields = new HashSet<string>();
        foreach (var p in args.EnumerateObject())
        {
            if (!fields.Add(p.Name) || open && p.Name != "credentialId" || p.Name switch
                {
                    "credentialId" or "name" or "username" or "secret" => p.Value.ValueKind != JsonValueKind.String,
                    "generate" => p.Value.ValueKind is not (JsonValueKind.True or JsonValueKind.False),
                    _ => true,
                })
                throw new InvalidDataException("Ungültiges Eingabefeld.");
        }
        bool create = !fields.Contains("credentialId");
        bool generate = Api.B(args, "generate");
        if (create && (open || !fields.Contains("name") || !generate && !fields.Contains("secret"))
            || !open && !generate && !fields.Overlaps(["name", "username", "secret"])
            || generate && fields.Contains("secret"))
            throw new InvalidDataException("Zugangsdaten prüfen.");
        if (fields.Contains("name")) Validation.Text(Api.S(args, "name"), 200, "Name", true);
        if (fields.Contains("username")) Validation.Text(Api.S(args, "username"), 500, "Konto");
        if (fields.Contains("secret")) Validation.Text(Api.S(args, "secret"), 32768, "Geheimnis", true);

        await workspace.VerifyTeamAccess();
        if (!open) workspace.DemandWritableTeam();
        var id = create ? Guid.NewGuid().ToString("N") : Api.S(args, "credentialId");
        var (display, revision) = workspace.Read(d =>
        {
            var existing = create ? null : d.Credentials.Single(c => c.Id == id);
            var summary = existing is null ? "Neuer Zugang"
                : $"{Json.Write(existing.Name)} · {Json.Write(existing.Username)}\nID · {Json.Write(id)}";
            if (open) summary = "Eintrag lokal öffnen\n" + summary;
            else
            {
                if (fields.Contains("name")) summary += "\nNeuer Name · " + Json.Write(Api.S(args, "name"));
                if (fields.Contains("username")) summary += "\nNeues Konto · " + Json.Write(Api.S(args, "username"));
                summary += generate ? "\nGeheimnis lokal neu erzeugen."
                    : fields.Contains("secret") ? "\nGeheimnis vom KI-Client übernehmen." : "\nGeheimnis beibehalten.";
            }
            return (summary, existing is null ? null : CredentialRevision(existing));
        });

        Credential? Current(WorkspaceData d)
        {
            var current = d.Credentials.SingleOrDefault(c => c.Id == id);
            if (!Active(g) || (current is null ? null : CredentialRevision(current)) != revision)
                throw new InvalidOperationException("Zugang oder Freigabe wurde geändert.");
            return current;
        }
        if (open)
        {
            await RequestApproval(g, "vault", display, d => new { action = "vault", credentialId = Current(d)!.Id });
            return new { approved = true };
        }

        await RequestApproval(g, "vault-save", display);
        await workspace.VerifyTeamAccess();
        workspace.Change(d =>
        {
            var previous = Current(d);
            // Use the ordinary history and TOTP preservation path. Never accept
            // assignments, URLs, history, TOTP or other client-supplied fields.
            var credential = new
            {
                id,
                name = fields.Contains("name") ? Api.S(args, "name") : previous!.Name,
                username = fields.Contains("username") ? Api.S(args, "username") : previous?.Username ?? "",
                kind = previous?.Kind ?? "password", url = previous?.Url ?? "",
                serverId = previous?.ServerId ?? "", repositoryId = previous?.RepositoryId ?? "",
                secret = generate ? PasswordGenerator.Generate(args) : Api.S(args, "secret"),
            };
            return VaultSecurity.Save(d, JsonSerializer.SerializeToElement(new { credential }, Json.Options));
        });
        // Only a newly generated opaque identifier can leave the broker. Imported
        // identifiers of existing entries may contain real names or addresses.
        if (create) return new { saved = true, credentialId = id };
        return new { saved = true };
    }
}
