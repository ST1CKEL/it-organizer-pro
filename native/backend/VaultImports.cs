using System.Globalization;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Xml;
using System.Xml.Linq;
using Microsoft.VisualBasic.FileIO;

namespace Organizer;

// Only user-selected plaintext exports. A preview retains a file digest and
// workspace revision, never the decrypted import or any row content.
internal sealed class VaultImports
{
    sealed record Plan(string Id, string Path, byte[] Hash, int Generation, long Revision, long Until);
    Plan? pending;
    internal void Clear() => Interlocked.Exchange(ref pending, null);
    static InvalidDataException Stale() => new("Exportdatei oder Arbeitsbereich geändert. Bitte erneut prüfen.");

    internal object Preview(Workspace workspace, string selected)
    {
        workspace.DemandWritableTeam();
        var generation = workspace.Generation;
        var revision = workspace.CatalogRevision;
        var path = CryptoStore.UserFile(selected);
        var batch = Read(path);
        return workspace.Read(d =>
        {
            if (workspace.Generation != generation || workspace.CatalogRevision != revision) throw Stale();
            var fresh = batch.NewEntries(d);
            var id = Guid.NewGuid().ToString("N");
            Interlocked.Exchange(ref pending, new(id, path, batch.Hash, generation, revision, Environment.TickCount64 + 300000));
            return new
            {
                id, batch.Format, batch.Skipped, batch.Omitted,
                added = fresh.Count, duplicates = batch.Accounts.Count - fresh.Count, totp = fresh.Count(c => c.Totp is not null),
            };
        });
    }

    internal object Apply(Workspace workspace, string id, bool confirmed)
    {
        if (!confirmed) throw new InvalidDataException("Import ausdrücklich bestätigen.");
        var plan = Volatile.Read(ref pending);
        if (plan is null || plan.Id != id || plan.Until <= Environment.TickCount64
            || plan.Generation != workspace.Generation || plan.Revision != workspace.CatalogRevision)
            throw Stale();
        var batch = Read(plan.Path);
        if (!CryptographicOperations.FixedTimeEquals(batch.Hash, plan.Hash)) throw Stale();
        return workspace.Change(d =>
        {
            if (plan.Generation != workspace.Generation || plan.Revision != workspace.CatalogRevision
                || plan.Until <= Environment.TickCount64 || Interlocked.CompareExchange(ref pending, null, plan) != plan)
                throw Stale();
            var fresh = batch.NewEntries(d);
            d.Credentials.AddRange(fresh);
            return new { added = fresh.Count };
        });
    }

    sealed class Batch(byte[] hash)
    {
        internal readonly byte[] Hash = hash;
        internal readonly List<Credential> Accounts = [];
        internal string Format = "";
        internal int Skipped, Omitted;

        internal List<Credential> NewEntries(WorkspaceData d)
        {
            static (string, string, string, string, string?) Key(Credential c) => (c.Name, c.Username, c.Url, c.Secret, c.Totp);
            var seen = d.Credentials.Where(c => c.Kind == "password").Select(Key).ToHashSet();
            var added = Accounts.Where(c => seen.Add(Key(c))).ToList();
            if (d.Credentials.Count + added.Count > 10000)
                throw new InvalidDataException("Zu viele Zugänge für diesen Arbeitsbereich.");
            return added;
        }

        internal void Add(string name, string user, string password, string url, string otp, string expires = "", string domain = "")
        {
            if (user.Length > 0 && !user.Contains('\\') && !user.Contains('@') && !string.IsNullOrWhiteSpace(domain))
                user = domain.Trim() + "\\" + user;
            if (Accounts.Count >= 10000) throw new InvalidDataException();
            if (string.IsNullOrWhiteSpace(password) || password.StartsWith("{REF:", StringComparison.OrdinalIgnoreCase)
                || password.Length > 32768 || name.Length > 200 || user.Length > 500 || password.Contains('\0')
                || name.Contains('\0') || user.Contains('\0') || string.IsNullOrWhiteSpace(name))
            {
                Skipped++;
                return;
            }
            var account = new Credential { Name = name.Trim(), Username = user, Secret = password };
            if (!string.IsNullOrWhiteSpace(url))
            {
                // Imported URLs can contain access tokens even in a path. Keep only the origin.
                if (url.Length <= 4096 && Uri.TryCreate(url, UriKind.Absolute, out var uri)
                    && uri.Scheme is "http" or "https" && uri.UserInfo.Length == 0)
                    account.Url = uri.GetLeftPart(UriPartial.Authority);
                else Omitted++;
            }
            if (!string.IsNullOrWhiteSpace(otp))
            {
                try { Authenticator.Validate(otp); account.Totp = otp; }
                catch (InvalidDataException) { Omitted++; }
            }
            if (!string.IsNullOrWhiteSpace(expires))
            {
                if (DateTimeOffset.TryParse(expires, CultureInfo.InvariantCulture, DateTimeStyles.AssumeUniversal, out var date))
                    account.ExpiresOn = date.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture);
                else Omitted++;
            }
            Accounts.Add(account);
        }
    }

    static Batch Read(string path)
    {
        try
        {
            var ext = Path.GetExtension(path).ToLowerInvariant();
            if (ext is not (".json" or ".csv" or ".xml")) throw new InvalidDataException();
            using var stream = File.OpenRead(path);
            if (stream.Length is < 1 or > 8_000_000) throw new InvalidDataException();
            var bytes = new byte[stream.Length];
            try
            {
                stream.ReadExactly(bytes);
                var batch = new Batch(SHA256.HashData(bytes));
                using var reader = new StreamReader(new MemoryStream(bytes), new UTF8Encoding(false, true), true);
                var text = reader.ReadToEnd();
                if (text.Contains('\0')) throw new InvalidDataException();
                switch (ext)
                {
                    case ".json": ParseJson(batch, text); break;
                    case ".csv": ParseCsv(batch, text); break;
                    case ".xml": ParseXml(batch, text); break;
                }
                if (batch.Accounts.Count == 0) throw new InvalidDataException();
                return batch;
            }
            finally { CryptographicOperations.ZeroMemory(bytes); }
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or InvalidDataException
            or JsonException or XmlException or MalformedLineException or ArgumentException or InvalidOperationException or FormatException)
        {
            // Parser messages can include the source line or part of a password.
            throw new InvalidDataException("Kein lesbarer Klartext-Export mit Passwörtern. JSON, CSV oder XML bis 8 MB wählen.");
        }
    }

    static string Key(string value) => new(value.Where(char.IsLetterOrDigit).Select(char.ToLowerInvariant).ToArray());

    static void ParseCsv(Batch batch, string text)
    {
        var lineEnd = text.IndexOfAny(['\n', '\r']);
        if (lineEnd is < 1 or > 16384) throw new InvalidDataException();
        var header = text[..lineEnd];
        var delimiter = new[] { ',', ';', '\t' }.MaxBy(c => header.Count(v => v == c));
        using var parser = new TextFieldParser(new StringReader(text)) { HasFieldsEnclosedInQuotes = true, TrimWhiteSpace = false };
        parser.SetDelimiters(delimiter.ToString());
        var names = parser.ReadFields()!.Select(Key).ToArray();
        if (names.Length > 256 || names.Distinct().Count() != names.Length) throw new InvalidDataException();
        int Column(params string[] labels) => Array.FindIndex(names, labels.Contains);
        int name = Column("name", "title", "account", "connectionname", "entryname", "titel"),
            pass = Column("loginpassword", "password", "passwort", "credentialpassword", "cleartextpassword", "plainpassword"),
            user = Column("loginusername", "username", "loginname", "benutzername", "user", "credentialusername"),
            url = Column("loginuri", "url", "website", "webaddress"),
            otp = Column("logintotp", "totp", "otp", "timeotpsecretbase32"),
            expires = Column("expirytime", "expireson", "expirationdate"), type = Column("type"), domain = Column("domain", "domainname");
        if (pass < 0 || name < 0 || user < 0) throw new InvalidDataException();
        bool bitwarden = names[pass] == "loginpassword";
        batch.Format = bitwarden ? "Bitwarden CSV" : "KeePass / Devolutions CSV";
        while (!parser.EndOfData)
        {
            var row = parser.ReadFields();
            if (row is null || row.Length != names.Length) throw new InvalidDataException();
            if (bitwarden && type >= 0 && row[type] != "login") { batch.Skipped++; continue; }
            string Get(int index) => index < 0 ? "" : row[index];
            batch.Add(Get(name), Get(user), Get(pass), Get(url), Get(otp), Get(expires), Get(domain));
        }
    }

    static void ParseJson(Batch batch, string text)
    {
        using var document = JsonDocument.Parse(text);
        var root = document.RootElement;
        static JsonElement Field(JsonElement obj, string name) => obj.ValueKind == JsonValueKind.Object
            ? obj.EnumerateObject().FirstOrDefault(p => p.Name.Equals(name, StringComparison.OrdinalIgnoreCase)).Value : default;
        static string Read(JsonElement obj, string name) => Field(obj, name) is { ValueKind: JsonValueKind.String } v ? v.GetString()! : "";
        static bool Encrypted(JsonElement value) =>
            new[] { "encrypted", "isEncrypted", "passwordEncrypted" }.Any(name =>
                Field(value, name).ValueKind == JsonValueKind.True || Read(value, name).Equals("true", StringComparison.OrdinalIgnoreCase));
        if (Encrypted(root)) throw new InvalidDataException();
        var items = Field(root, "items");
        bool bitwarden = items.ValueKind == JsonValueKind.Array;
        if (!bitwarden) items = root.ValueKind == JsonValueKind.Array ? root : Field(root, "connections");
        batch.Format = bitwarden ? "Bitwarden JSON" : "Devolutions JSON";
        foreach (var row in items.EnumerateArray())
        {
            if (Field(row, "deletedDate").ValueKind == JsonValueKind.String
                || Encrypted(row))
            { batch.Skipped++; continue; }
            var login = Field(row, bitwarden ? "login" : "credentials");
            if (!bitwarden && login.ValueKind != JsonValueKind.Object) login = row;
            if (Encrypted(login)) { batch.Skipped++; continue; }
            var url = Read(login, "url");
            var uris = Field(login, "uris");
            if (uris.ValueKind == JsonValueKind.Array && uris.GetArrayLength() > 0) url = Read(uris[0], "uri");
            batch.Add(Read(row, "name"), Read(login, "username"), Read(login, "password"), url, Read(login, "totp"),
                Read(row, "expirationDate"), Read(login, "domain"));
        }
    }

    static void ParseXml(Batch batch, string text)
    {
        using var xml = XmlReader.Create(new StringReader(text), new XmlReaderSettings
        {
            DtdProcessing = DtdProcessing.Prohibit, XmlResolver = null, MaxCharactersInDocument = 8_000_000,
        });
        var root = XDocument.Load(xml).Root ?? throw new InvalidDataException();
        static XElement? Child(XElement e, string key) => e.Elements().FirstOrDefault(x => x.Name.LocalName.Equals(key, StringComparison.OrdinalIgnoreCase));
        static string Get(XElement e, string key) => Child(e, key)?.Value ?? "";
        static bool Protected(XElement x)
        {
            static bool Flag(string name, string value) =>
                Key(name) is "encrypted" or "isencrypted" or "passwordencrypted" or "protected"
                && (value == "1" || value.Equals("true", StringComparison.OrdinalIgnoreCase));
            return x.Attributes().Any(a => Flag(a.Name.LocalName, a.Value))
                || x.Elements().Any(e => !e.HasElements && Flag(e.Name.LocalName, e.Value));
        }
        if (Protected(root)) throw new InvalidDataException();
        if (root.Name.LocalName == "KeePassFile")
        {
            batch.Format = "KeePass XML";
            var recycle = root.Element("Meta")?.Element("RecycleBinUUID")?.Value;
            foreach (var entry in root.Descendants("Entry").Where(x => x.Parent?.Name == "Group"))
            {
                if (entry.Ancestors("History").Any() || !string.IsNullOrEmpty(recycle)
                    && entry.Ancestors("Group").Any(group => Get(group, "UUID") == recycle))
                    continue;
                var fields = entry.Elements("String").Where(e => e.Element("Value") is { } v && !Protected(v))
                    .ToDictionary(e => Get(e, "Key"), e => Get(e, "Value"), StringComparer.OrdinalIgnoreCase);
                string Value(string key) => fields.GetValueOrDefault(key, "");
                var times = entry.Element("Times");
                var expires = times is not null && Get(times, "Expires").Equals("true", StringComparison.OrdinalIgnoreCase)
                    ? Get(times, "ExpiryTime") : "";
                var otp = Value("otp");
                if (otp.Length == 0 && Value("TimeOtp-Secret-Base32").Length > 0)
                {
                    otp = "otpauth://totp/import?secret=" + Uri.EscapeDataString(Value("TimeOtp-Secret-Base32"));
                    if (Value("TimeOtp-Length").Length > 0) otp += "&digits=" + Uri.EscapeDataString(Value("TimeOtp-Length"));
                    if (Value("TimeOtp-Period").Length > 0) otp += "&period=" + Uri.EscapeDataString(Value("TimeOtp-Period"));
                    if (Value("TimeOtp-Algorithm").Length > 0) otp += "&algorithm=" + Uri.EscapeDataString(
                        Key(Value("TimeOtp-Algorithm")).Replace("hmac", ""));
                }
                batch.Add(Value("Title"), Value("UserName"), Value("Password"), Value("URL"), otp, expires);
            }
            return;
        }
        batch.Format = "Devolutions XML";
        foreach (var entry in root.DescendantsAndSelf().Where(e => e.Name.LocalName == "Connection"))
        {
            var login = Child(entry, "Credentials") ?? entry;
            if (Protected(entry) || Protected(login) || Child(login, "Password") is { } pass && Protected(pass))
            { batch.Skipped++; continue; }
            batch.Add(Get(entry, "Name"), Get(login, "UserName"), Get(login, "Password"),
                Get(entry, "Url"), Get(login, "Totp"), Get(entry, "ExpirationDate"), Get(login, "Domain"));
        }
    }
}
