using System.Security.Cryptography;
using System.Text.Json;

namespace Organizer;

// Only save-rdp-profile establishes an association. Neither a generic server edit
// nor an imported server package may re-use a password at a different endpoint.
public sealed record RdpProfile(
    string CredentialId = "", string GatewayId = "", string GatewayCredentialId = "",
    string Fingerprint = "", string Binding = ""
);

internal sealed class RdpProfiles(WorkspaceData data)
{
    readonly Dictionary<string, Server> servers = data.Servers.ToDictionary(s => s.Id);
    readonly Dictionary<string, Credential> credentials = data.Credentials.ToDictionary(c => c.Id);

    internal static string Host(Server server)
    {
        Validation.Target(server);
        var host = server.Host;
        if (host.StartsWith('[') && host.EndsWith(']'))
        {
            host = host[1..^1];
            if (Uri.CheckHostName(host) != UriHostNameType.IPv6)
                throw new InvalidDataException("Ungültige IPv6-Adresse für RDP.");
        }
        if (host.Contains('%') || Uri.CheckHostName(host) == UriHostNameType.Unknown)
            throw new InvalidDataException("Für RDP einen Hostnamen oder eine IP-Adresse ohne Port und Pfad angeben.");
        return host;
    }

    Credential Password(string id, Server server)
    {
        if (!credentials.TryGetValue(id, out var c) || !c.AssignedTo(server.Id)
            || c.Kind != "password" || c.RepositoryId.Length != 0)
            throw new InvalidDataException("Ein zum jeweiligen Server gehörendes Passwort auswählen.");
        return c;
    }

    internal sealed record Route(Server Target, Credential? Login, Server? Gateway, Credential? GatewayLogin, string? SavedBinding = null)
    {
        internal string User => Login?.Username is { Length: > 0 } user ? user : Target.User;
        internal string GatewayUser => GatewayLogin?.Username is { Length: > 0 } user ? user : Gateway?.User ?? "";

        // The binding contains no passwords. Rotating a password does not require
        // another certificate confirmation, but changing either endpoint does.
        internal string Binding => SavedBinding ?? Convert.ToHexString(SHA256.HashData(JsonSerializer.SerializeToUtf8Bytes(new
        {
            Target.Id, Target.Host, Target.Port, User, credentialId = Login?.Id,
            gatewayId = Gateway?.Id, gatewayHost = Gateway?.Host, gatewayPort = Gateway?.Port,
            GatewayUser, gatewayCredentialId = GatewayLogin?.Id,
        })));
    }

    internal Route Resolve(string id, RdpProfile profile, string? credentialId = null, string? gatewayCredentialId = null)
    {
        if (!servers.TryGetValue(id, out var target) || target.Protocol != "RDP" || target.Archived)
            throw new InvalidDataException("Einen aktiven RDP-Server auswählen.");
        _ = Host(target);
        Validation.Text(profile.CredentialId, 100, "RDP-Zugang");
        Validation.Text(profile.GatewayId, 100, "RD-Gateway");
        Validation.Text(profile.GatewayCredentialId, 100, "Gateway-Zugang");
        Validation.Text(profile.Fingerprint, 64, "Zertifikat");
        if (profile.Fingerprint.Length != 0 && (profile.Fingerprint.Length != 64 || !profile.Fingerprint.All(Uri.IsHexDigit)))
            throw new InvalidDataException("Zertifikat als SHA-256 mit 64 Hexadezimalzeichen angeben.");
        var login = profile.CredentialId.Length > 0 ? Password(profile.CredentialId, target) : null;
        Server? gateway = null;
        Credential? gatewayLogin = null;
        if (profile.GatewayId.Length > 0)
        {
            if (!servers.TryGetValue(profile.GatewayId, out gateway) || gateway.Archived
                || gateway.Protocol != "HTTPS" || !string.Equals(gateway.Role, "RD-Gateway", StringComparison.OrdinalIgnoreCase))
                throw new InvalidDataException("Als RD-Gateway einen aktiven HTTPS-Server mit der Rolle RD-Gateway wählen.");
            _ = Host(gateway);
            gatewayLogin = Password(profile.GatewayCredentialId, gateway);
        }
        else if (profile.GatewayCredentialId.Length != 0)
            throw new InvalidDataException("Gateway-Zugang nur gemeinsam mit dem RD-Gateway angeben.");
        var route = new Route(target, login, gateway, gatewayLogin);
        if (login is not null && login == gatewayLogin)
            throw new InvalidDataException("Für das Gateway einen eigenen Zugang wählen.");
        if (credentialId is not null || gatewayCredentialId is not null)
        {
            // A one-off account selection never changes the stored route or certificate.
            if (credentialId is not null)
                login = credentialId.Length == 0 ? null : Password(credentialId, target);
            if (gatewayCredentialId is not null)
            {
                if (gateway is not null) gatewayLogin = Password(gatewayCredentialId, gateway);
                else if (gatewayCredentialId.Length != 0) throw new InvalidDataException("RD-Gateway fehlt.");
            }
            if (login is not null && login == gatewayLogin)
                throw new InvalidDataException("Für das Gateway einen eigenen Zugang wählen.");
            route = new Route(target, login, gateway, gatewayLogin, route.Binding);
        }
        if (login is not null) Validation.Text(route.User, 500, "RDP-Benutzer", true);
        if (gateway is not null) Validation.Text(route.GatewayUser, 500, "Gateway-Benutzer", true);
        return route;
    }

    // Ordinary edits invalidate affected associations. Other writes (including
    // catalog and team merges) must satisfy the binding or fail validation.
    internal static void Check(WorkspaceData data, bool clearInvalid = false)
    {
        RdpProfiles? index = null;
        foreach (var server in data.Servers)
        {
            if (server.Rdp is not { } profile) continue;
            index ??= new(data);
            try
            {
                if (index.Resolve(server.Id, profile).Binding != profile.Binding)
                    throw new InvalidDataException("RDP-Ziel wurde geändert. RDP-Zugang erneut zuordnen.");
            }
            catch (InvalidDataException) when (clearInvalid) { server.Rdp = null; }
        }
    }
}
