using System.Text.Json;
using System.Text.Json.Serialization;
using System.Text.RegularExpressions;

namespace Organizer;

public static class Json
{
    public static readonly JsonSerializerOptions Options = new(JsonSerializerDefaults.Web)
    {
        WriteIndented = false,
        UnmappedMemberHandling = JsonUnmappedMemberHandling.Disallow,
    };

    public static T Read<T>(string value) =>
        JsonSerializer.Deserialize<T>(value, Options)
        ?? throw new InvalidDataException("Datei enthält keine Daten.");

    public static string Write<T>(T value) => JsonSerializer.Serialize(value, Options);

    public static T Clone<T>(T value) => Read<T>(Write(value));
}

public sealed class WorkspaceData
{
    public int Version { get; set; } = 2;

    [JsonIgnore]
    public bool MigratedFromV1 { get; set; }
    public List<Server> Servers { get; set; } = [];
    public List<KeyRecord> Keys { get; set; } = [];
    public List<Credential> Credentials { get; set; } = [];
    public List<Server> Templates { get; set; } = [];
    public Dictionary<string, KeyMaterial> PrivateKeys { get; set; } = [];
    public Dictionary<string, Attachment> Attachments { get; set; } = [];
    public List<HostPin> HostPins { get; set; } = [];
    public List<AuditEntry> Audit { get; set; } = [];
    public Settings Settings { get; set; } = new();
}

public sealed class Server
{
    int? port;
    internal static int DefaultPort(string? protocol) => protocol switch { "RDP" => 3389, "HTTPS" => 443, _ => 22 };
    internal bool HasExplicitPort => port.HasValue;
    public string Id { get; set; } = Guid.NewGuid().ToString("N");
    public string Name { get; set; } = "";
    public string Host { get; set; } = "";
    public int Port { get => port ?? DefaultPort(Protocol); set => port = value; }
    public string User { get; set; } = "";
    public string Protocol { get; set; } = "SSH";
    public string Project { get; set; } = "Meine Server";
    public string Environment { get; set; } = "Unbekannt";
    public string Os { get; set; } = "";
    public string Role { get; set; } = "";
    public string Purpose { get; set; } = "";
    public string Owner { get; set; } = "";
    public string Network { get; set; } = "";
    public List<string> Services { get; set; } = [];
    public VncProfile? Vnc { get; set; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public RdpProfile? Rdp { get; set; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? GuacamoleUrl { get; set => field = value == "" ? null : value; }
    public string KeyId { get; set; } = "";
    public bool Favorite { get; set; }
    public bool Archived { get; set; }
    public string Evidence { get; set; } = "documented";
    public string Source { get; set; } = "Manuell erfasst";
    public List<Note> Notes { get; set; } = [];
    public List<Repository> Repositories { get; set; } = [];
    public List<Reminder> Reminders { get; set; } = [];
    public List<HistoryEntry> History { get; set; } = [];
}

public sealed class Note
{
    public string Id { get; set; } = Guid.NewGuid().ToString("N");
    public string Title { get; set; } = "";
    public string Text { get; set; } = "";
    public string Source { get; set; } = "Manuell erfasst";
    public string Date { get; set; } = DateTime.Today.ToString("yyyy-MM-dd");
    public bool Archived { get; set; }
    public List<AttachmentRef> Attachments { get; set; } = [];
}

public sealed record AttachmentRef(string Id, string Name, long Size);

public sealed record Attachment(string Name, byte[] Content);

public sealed record HistoryEntry(string Text, string Date);

public sealed class Repository
{
    public string Id { get; set; } = Guid.NewGuid().ToString("N");
    public string Name { get; set; } = "";
    public string Remote { get; set; } = "";
    public string Path { get; set; } = "";
    public string Branch { get; set; } = "main";
    public string KeyId { get; set; } = "";
    public string Account { get; set; } = "git";
    public string Notes { get; set; } = "";
}

public sealed class Reminder
{
    public string Id { get; set; } = Guid.NewGuid().ToString("N");
    public string Title { get; set; } = "";
    public string Kind { get; set; } = "maintenance";
    public string Due { get; set; } = DateTime.Today.ToString("yyyy-MM-dd");
    public string Owner { get; set; } = "";
    public bool Done { get; set; }
    public int RepeatDays { get; set; }
}

public sealed class KeyRecord
{
    public string Id { get; set; } = Guid.NewGuid().ToString("N");
    public string Name { get; set; } = "";
    public string Fingerprint { get; set; } = "";
    public string Type { get; set; } = "";
    public string Purpose { get; set; } = "";
    public string Created { get; set; } = DateTime.Today.ToString("yyyy-MM-dd");
    public string PublicKey { get; set; } = "";
    public bool Archived { get; set; }
}

public sealed class VncProfile
{
    public string Transport { get; set; } = "ssh";
    public string Host { get; set; } = "127.0.0.1";
    public int Port { get; set; } = 5900;

    // Empty gateway means the target server itself. Unresolved imported IDs stay unresolved.
    public string GatewayId { get; set; } = "";
    public string CredentialId { get; set; } = "";
}

public sealed record KeyMaterial(string Pem, string Passphrase);

public sealed class Credential
{
    public string Id { get; set; } = Guid.NewGuid().ToString("N");
    public string Name { get; set; } = "";
    public string Kind { get; set; } = "password";
    public string ServerId { get; set; } = "";
    public string RepositoryId { get; set; } = "";
    public string Username { get; set; } = "";
    public string Url { get; set; } = "";
    public string Secret { get; set; } = "";
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string[]? ServerIds { get; set; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? ExpiresOn { get; set; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public int? ReminderDays { get; set; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? Totp { get; set; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public List<PreviousPassword>? PasswordHistory { get; set; }

    internal bool AssignedTo(string serverId) => serverId.Length > 0
        && (ServerId == serverId || ServerIds?.Contains(serverId, StringComparer.Ordinal) == true);
}

public sealed record PreviousPassword(string Secret, long ReplacedAt);

public sealed record HostPin(
    string Host,
    int Port,
    string Fingerprint,
    long ConfirmedAt,
    // Host key algorithm negotiated at confirmation; absent for older pins, which keep working as before.
    [property: System.Text.Json.Serialization.JsonIgnore(Condition = System.Text.Json.Serialization.JsonIgnoreCondition.WhenWritingNull)]
        string? Algorithm = null
);

public sealed record AuditEntry(
    long Time,
    string ServerId,
    string Client,
    string Action,
    string Result,
    string CommandHash
);

public sealed class Settings
{
    // Per device and workspace, excluded from SharedPayload and portable backups.
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public List<TabLabel>? TabLabels { get; set; }
    public int IdleMinutes { get; set; } = 15;
    public string BackupDirectory { get; set; } = "";
    // Read legacy plans, but never serialize the retired password field.
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWriting)]
    public string BackupPassphrase { get; set; } = "";
    public int BackupHours { get; set; } = 24;
    public int BackupRetention { get; set; } = 10;
    public long LastBackup { get; set; }
    public string LastBackupPath { get; set; } = "";
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingDefault)]
    public long LastAutomaticBackup { get; set; }

    internal void KeepTabsFor(List<Server> servers)
    {
        if (TabLabels is null) return;
        var ids = servers.Select(s => s.Id).ToHashSet();
        TabLabels.RemoveAll(label => !ids.Contains(label.Id));
        if (TabLabels.Count == 0) TabLabels = null;
    }
}

public sealed record TabLabel(string Id, string Protocol, int Slot, string Alias, string Group)
{
    static bool Valid(string? text, int limit) =>
        text is not null && text.EnumerateRunes().Count() <= limit
        && !text.Any(c => char.IsControl(c) || c is >= '\u202a' and <= '\u202e' or >= '\u2066' and <= '\u2069');

    internal void Check()
    {
        Validation.Text(Id, 100, "Serverkennung", true);
        if (Protocol is not ("SSH" or "VNC" or "RDP") || Slot is < 1 or > 256
            || !Valid(Alias, 48) || !Valid(Group, 32))
            throw new InvalidDataException("Ungültige Tabzuordnung. Maximal 48 Zeichen für den Namen und 32 für die Gruppe.");
    }
}

public static class Validation
{
    public static void Text(string value, int max, string label, bool required = false)
    {
        if (
            value is null
            || value.Length > max
            || (required && string.IsNullOrWhiteSpace(value))
            || value.Contains('\0')
        )
            throw new InvalidDataException($"{label}: Eingabe fehlt oder ist zu lang.");
    }

    public static void Password(string value)
    {
        if (string.IsNullOrWhiteSpace(value) || value.EnumerateRunes().Count() is < 12 or > 1024)
            throw new InvalidDataException("Passphrase: 12 bis 1.024 Zeichen verwenden.");
    }

    // Existing vaults and exports retain their original unlock rules.
    public static void MasterPassword(string value)
    {
        if (string.IsNullOrWhiteSpace(value) || value.EnumerateRunes().Count() is < 15 or > 1024)
            throw new InvalidDataException("Master-Passphrase mit 15 bis 1.024 Zeichen verwenden.");
    }

    public static void Target(Server s, bool login = false)
    {
        Text(s.Host, 255, "Adresse", true);
        if (
            s.Host.StartsWith('-')
            || s.Host.Any(c => char.IsWhiteSpace(c) || char.IsControl(c))
            || s.Host.IndexOfAny(['/', '\\', '@', '\'', '"', ';', '`', '$']) >= 0
            || s.Port is < 1 or > 65535
        )
            throw new InvalidDataException("Ungültige Serveradresse oder Port.");
        if (
            login
            && (
                string.IsNullOrWhiteSpace(s.User)
                || s.User.StartsWith('-')
                || s.User.Any(c =>
                    !char.IsLetterOrDigit(c) && c is not '_' and not '-' and not '.' and not '@'
                )
            )
        )
            throw new InvalidDataException("Für SSH einen gültigen Benutzernamen angeben.");
    }

    public static void Url(string value)
    {
        if (value.Length == 0)
            return;
        if (
            !Uri.TryCreate(value, UriKind.Absolute, out var uri)
            || uri.Scheme is not "https" and not "http"
            || uri.UserInfo.Length > 0
            || uri.Query.Length > 0
            || uri.Fragment.Length > 0
        )
            throw new InvalidDataException(
                "Dienst-URL ohne Passwort, Token oder Abfrageparameter angeben."
            );
    }

    // Validate the literal authority before Uri normalizes aliases such as 127.1.
    // Guacamole uses a single base64url identifier in its client route.
    static readonly Regex GuacamoleLink = new(
        @"\A(?i:https?)://(?<host>[A-Za-z0-9._-]+|\[[0-9A-Fa-f:.]+\])(?::[0-9]{1,5})?"
        + @"(?<path>(?:/[A-Za-z0-9._~-]+)*/?)(?:#/(?:client/[A-Za-z0-9_-]+={0,2})?)?\z",
        RegexOptions.CultureInvariant | RegexOptions.NonBacktracking);

    static bool ValidGuacamoleUrl(string value)
    {
        if (value.Length > 4096) return false;
        var link = GuacamoleLink.Match(value);
        if (!link.Success || link.Groups["path"].Value.Split('/').Any(part => part is "." or "..")
            || !Uri.TryCreate(value, UriKind.Absolute, out var uri) || uri.Port is < 1 or > 65535)
            return false;
        var host = link.Groups["host"].Value;
        return uri.Scheme == "https"
            || uri.Scheme == "http" && (host is "127.0.0.1" or "[::1]" || host.Equals("localhost", StringComparison.OrdinalIgnoreCase));
    }

    static bool ValidGitRemote(string value)
    {
        if (value.Length == 0) return true;
        if (value.Any(c => char.IsWhiteSpace(c) || char.IsControl(c)) || value.IndexOfAny(['?', '#', '\\']) >= 0)
            return false;
        if (value.Contains("://", StringComparison.Ordinal))
        {
            if (!Uri.TryCreate(value, UriKind.Absolute, out var uri) || uri.Host.Length == 0)
                return false;
            return uri.Scheme switch
            {
                "http" or "https" => uri.UserInfo.Length == 0,
                "ssh" => !uri.UserInfo.Contains(':') && uri.AbsolutePath.Length > 1,
                _ => false,
            };
        }
        return System.Text.RegularExpressions.Regex.IsMatch(value,
            @"\A(?:[\w.-]+@)?(?:[\w.-]+|\[[0-9a-fA-F:]+\]):[\w./~%+@-]+\z");
    }

    public static void Check(WorkspaceData d)
    {
        if (
            d.Servers is null
            || d.Keys is null
            || d.Credentials is null
            || d.Templates is null
            || d.PrivateKeys is null
            || d.Attachments is null
            || d.HostPins is null
            || d.Audit is null
            || d.Settings is null
        )
            throw new InvalidDataException("Unvollständiger Arbeitsbereich.");
        if (
            d.Version != 2
            || d.Servers.Count > 10000
            || d.Keys.Count > 10000
            || d.Credentials.Count > 10000
        )
            throw new InvalidDataException("Unbekanntes Format oder zu viele Einträge.");
        void Unique(IEnumerable<string> ids)
        {
            var values = ids.ToList();
            if (
                values.Any(x => string.IsNullOrWhiteSpace(x) || x.Length > 100)
                || values.Distinct().Count() != values.Count
            )
                throw new InvalidDataException("Doppelte oder ungültige Kennung.");
        }
        Unique(d.Servers.Select(s => s.Id));
        Unique(d.Keys.Select(k => k.Id));
        Unique(d.Credentials.Select(c => c.Id));
        Unique(d.Templates.Select(t => t.Id));
        var keys = d.Keys.Select(k => k.Id).ToHashSet();
        foreach (var k in d.Keys)
        {
            Text(k.Name, 200, "Schlüsselname", true);
            Text(k.Fingerprint, 200, "Fingerprint");
            Text(k.PublicKey, 32768, "Öffentlicher Schlüssel");
            if (k.PublicKey.Length == 0)
                continue;
            var derived = Keys.Public(k.PublicKey, k.Name);
            if (derived.Fingerprint != k.Fingerprint)
                throw new InvalidDataException("Schlüssel und Fingerprint passen nicht zusammen.");
        }
        foreach (var pair in d.PrivateKeys)
        {
            if (!keys.Contains(pair.Key))
                throw new InvalidDataException("Private Schlüssel ohne Metadaten.");
            if (
                Keys.Parse(pair.Value.Pem, pair.Value.Passphrase, "").Fingerprint
                != d.Keys.Single(k => k.Id == pair.Key).Fingerprint
            )
                throw new InvalidDataException(
                    "Privater und öffentlicher Schlüssel passen nicht zusammen."
                );
        }
        foreach (var s in d.Servers)
        {
            Text(s.Name, 100, "Servername", true);
            Target(s);
            Text(s.User, 100, "Benutzer");
            Text(s.Project, 100, "Sammlung", true);
            if (s.Protocol is not "SSH" and not "RDP" and not "HTTPS")
                throw new InvalidDataException("Unbekanntes Protokoll.");
            if (s.GuacamoleUrl is { } url && !ValidGuacamoleUrl(url))
                throw new InvalidDataException(
                    "Guacamole-Adresse ohne Zugangsdaten oder Parameter angeben. HTTPS verwenden, HTTP nur lokal. "
                    + "Für eine Verbindung den Link mit #/client/ und der Verbindungskennung kopieren.");
            if (s.KeyId.Length > 0 && !keys.Contains(s.KeyId))
                throw new InvalidDataException("Server-Schlüssel fehlt.");
            if (s.Vnc is { } vnc)
            {
                if (vnc.Transport is not "direct" and not "ssh")
                    throw new InvalidDataException("Unbekannter VNC-Transport.");
                Target(new Server { Host = vnc.Host, Port = vnc.Port });
                Text(vnc.GatewayId, 100, "Gatewaykennung");
                Text(vnc.CredentialId, 100, "VNC-Zugang");
            }
            Unique(s.Notes.Select(n => n.Id));
            Unique(s.Repositories.Select(r => r.Id));
            Unique(s.Reminders.Select(r => r.Id));
            foreach (var n in s.Notes)
            {
                Text(n.Title, 200, "Notiztitel", true);
                Text(n.Text, 500000, "Notiz");
                foreach (var a in n.Attachments)
                    if (
                        !d.Attachments.TryGetValue(a.Id, out var file)
                        || file.Content.LongLength != a.Size
                    )
                        throw new InvalidDataException(
                            "Notizanhang fehlt oder hat eine andere Größe."
                        );
            }
            foreach (var r in s.Repositories)
            {
                Text(r.Name, 100, "Repository", true);
                Text(r.Remote, 4096, "Remote");
                Text(r.Path, 4096, "Pfad");
                if (r.KeyId.Length > 0 && !keys.Contains(r.KeyId))
                    throw new InvalidDataException("Git-Schlüssel fehlt.");
                if (!ValidGitRemote(r.Remote))
                    throw new InvalidDataException(
                        $"Server „{s.Name}“, Repository „{r.Name}“: Git-Adresse prüfen. "
                        + "Eine HTTP(S)- oder SSH-Adresse ohne Passwort oder Abfrageparameter verwenden, "
                        + "z. B. ssh://git.example/team/projekt.git.");
                if (
                    r.Path.Length > 0
                    && (!r.Path.StartsWith('/') || r.Path.Split('/').Contains(".."))
                )
                    throw new InvalidDataException("Absoluten Checkout-Pfad ohne .. angeben.");
            }
            foreach (var r in s.Reminders)
            {
                Text(r.Title, 200, "Termin", true);
                Text(r.Owner, 200, "Verantwortlicher");
                if (r.Kind is not "maintenance" and not "access" and not "rotation" and not "certificate")
                    throw new InvalidDataException("Ungültige Terminart.");
                if (
                    !DateOnly.TryParseExact(r.Due, "yyyy-MM-dd", out _)
                    || r.RepeatDays is < 0 or > 3650
                )
                    throw new InvalidDataException("Ungültiger Termin.");
            }
        }
        var serverIds = d.Servers.Select(server => server.Id).ToHashSet();
        foreach (var c in d.Credentials)
        {
            Text(c.Username, 500, "Zugangskonto");
            Text(c.Url, 4096, "Dienst-URL");
            Text(c.ServerId, 100, "Serverkennung");
            Text(c.RepositoryId, 100, "Repositorykennung");
            Text(c.Name, 200, "Zugangsname", true);
            Text(c.Secret, 32768, "Geheimnis", true);
            Url(c.Url);
            VaultSecurity.Check(c, serverIds);
            if (c.Kind is not "password" and not "token" and not "api-key")
                throw new InvalidDataException("Unbekannte Zugangsart.");
        }
        RdpProfiles.Check(d);
        Unique(d.HostPins.Select(p => p.Host + ":" + p.Port));
        foreach (var pin in d.HostPins)
        {
            Target(new Server { Host = pin.Host, Port = pin.Port });
            if (
                !System.Text.RegularExpressions.Regex.IsMatch(
                    pin.Fingerprint,
                    "^SHA256:[A-Za-z0-9+/]{43}$"
                )
                || pin.ConfirmedAt <= 0
                || !HostKeys.ValidAlgorithm(pin.Algorithm)
            )
                throw new InvalidDataException("Ungültiger bestätigter Hostschlüssel.");
        }
        if (d.Audit.Count > 20000 || d.Templates.Count > 500)
            throw new InvalidDataException("Zu viele Protokolle oder Vorlagen.");
        foreach (var audit in d.Audit)
        {
            if (audit.Time is < 0 or > 253402300799)
                throw new InvalidDataException("Ungültiger Protokollzeitpunkt.");
            Text(audit.Client, 200, "Client");
            Text(audit.Action, 200, "Aktion");
            Text(audit.Result, 500, "Ergebnis");
            Text(audit.CommandHash, 100, "Befehls-Hash");
        }
        foreach (var template in d.Templates)
        {
            Text(template.Name, 200, "Vorlagenname", true);
            if (template.GuacamoleUrl is not null)
                throw new InvalidDataException("Vorlagen dürfen keine Guacamole-Verbindung enthalten.");
            if (template.Rdp is not null)
                throw new InvalidDataException("Vorlagen dürfen keinen RDP-Zugang enthalten.");
        }
        if (d.Attachments.Values.Sum(f => (long)f.Content.Length) > 20_000_000)
            throw new InvalidDataException("Anhänge dürfen zusammen höchstens 20 MB belegen.");
        if (d.Settings.TabLabels is { } labels)
        {
            if (labels.Count > 10_000 || labels.Any(l => l is null)
                || labels.DistinctBy(l => (l.Id, l.Protocol, l.Slot)).Count() != labels.Count)
                throw new InvalidDataException("Ungültige, doppelte oder zu viele Tabzuordnungen.");
            foreach (var label in labels) label.Check();
        }
        if (
            d.Settings.IdleMinutes is < 1 or > 60
            || d.Settings.BackupHours is < 1 or > 720
            || d.Settings.BackupRetention is < 1 or > 100
        )
            throw new InvalidDataException("Ungültige Sicherheitseinstellungen.");
    }
}
