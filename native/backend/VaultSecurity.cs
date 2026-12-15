using System.Buffers.Binary;
using System.Globalization;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

namespace Organizer;

internal static class VaultSecurity
{
    internal const int HistoryLimit = 5;

    // A local estimate, not a breach check. Common sequences, repeated patterns
    // and account names must not look strong just because they have many characters.
    internal static int Strength(Credential c)
    {
        var s = c.Secret;
        int length = 0, classes = 0;
        var distinct = new HashSet<Rune>();
        foreach (var rune in s.EnumerateRunes())
        {
            length++;
            classes |= Rune.IsLower(rune) ? 1 : Rune.IsUpper(rune) ? 2 : Rune.IsDigit(rune) ? 4 : 8;
            distinct.Add(rune);
        }
        if (length < 10 || distinct.Count < 6
            || c.Username.Length >= 5 && s.Contains(c.Username, StringComparison.OrdinalIgnoreCase)
            || new[] { "password", "passwort", "qwert", "123456", "abcdef", "letmein", "welcome", "willkommen", "admin123" }
                .Any(w => s.Contains(w, StringComparison.OrdinalIgnoreCase)))
            return 0;
        for (int n = 1; n <= Math.Min(16, s.Length / 2); n++)
            if (s.AsSpan(n).SequenceEqual(s.AsSpan(0, s.Length - n))) return 0;
        int variety = System.Numerics.BitOperations.PopCount((uint)classes);
        if (distinct.Count < 8 || length < 12 || length < 16 && variety < 3) return 1;
        return length >= 16 && variety >= 3 || length >= 22 && distinct.Count >= 12 ? 3 : 2;
    }

    internal static object Health(WorkspaceData d)
    {
        var counts = d.Credentials.Where(c => c.Kind == "password")
            .CountBy(c => c.Secret, StringComparer.Ordinal).ToDictionary();
        return d.Credentials.ToDictionary(c => c.Id, c => new
        {
            strength = c.Kind == "password" ? Strength(c) : -1,
            reused = c.Kind == "password" && counts[c.Secret] > 1,
            hasTotp = c.Totp is not null,
            history = c.PasswordHistory?.Select(v => new
            {
                v.ReplacedAt,
                label = DateTimeOffset.FromUnixTimeMilliseconds(v.ReplacedAt).ToLocalTime().ToString("dd.MM.yyyy HH:mm", CultureInfo.InvariantCulture),
            }).ToArray() ?? [],
            remindOn = c.ExpiresOn is null ? "" : DateOnly.FromDayNumber(Math.Max(0,
                DateOnly.ParseExact(c.ExpiresOn, "yyyy-MM-dd", CultureInfo.InvariantCulture).DayNumber - (c.ReminderDays ?? 14)))
                .ToString("yyyy-MM-dd", CultureInfo.InvariantCulture),
        });
    }

    internal static void Check(Credential c, HashSet<string> servers)
    {
        if (c.ExpiresOn is not null && !DateOnly.TryParseExact(c.ExpiresOn, "yyyy-MM-dd",
                CultureInfo.InvariantCulture, DateTimeStyles.None, out _) || c.ReminderDays is < 0 or > 365)
            throw new InvalidDataException("Ablaufdatum als JJJJ-MM-TT und Vorlauf von 0 bis 365 Tagen angeben.");
        if (c.ServerIds is { Length: > 0 } ids && (ids.Length > 256 || c.RepositoryId.Length > 0
            || ids.Distinct().Count() != ids.Length || ids.Any(id => !servers.Contains(id) || id == c.ServerId)))
            throw new InvalidDataException("Bis zu 256 weitere Server ohne Repository und ohne doppelte Zuordnungen auswählen.");
        if (c.PasswordHistory is { } history)
        {
            if (history.Count > HistoryLimit || history.Select(v => v.ReplacedAt).Distinct().Count() != history.Count
                || history.Any(v => v.ReplacedAt is < 1 or > 253402300799999) || c.Kind != "password")
                throw new InvalidDataException("Ungültiger Passwortverlauf.");
            foreach (var version in history)
                Validation.Text(version.Secret, 32768, "Früheres Passwort", true);
        }
        if (c.Totp is not null) Authenticator.Validate(c.Totp);
    }

    internal static string Save(WorkspaceData data, JsonElement args)
    {
        var fields = args.GetProperty("credential");
        var c = Api.D<Credential>(args, "credential");
        var i = data.Credentials.FindIndex(x => x.Id == c.Id);
        var previous = i < 0 ? null : data.Credentials[i];
        if (previous is not null)
        {
            if (c.Secret.Length == 0) c.Secret = previous.Secret;
            if (!fields.TryGetProperty("serverIds", out _)) c.ServerIds = previous.ServerIds;
            if (!fields.TryGetProperty("expiresOn", out _)) c.ExpiresOn = previous.ExpiresOn;
            if (!fields.TryGetProperty("reminderDays", out _)) c.ReminderDays = previous.ReminderDays;
        }
        if (string.IsNullOrEmpty(c.ExpiresOn)) c.ExpiresOn = null;
        if (c.ExpiresOn is null) c.ReminderDays = null;
        if (c.ServerIds?.Length == 0) c.ServerIds = null;
        if (c.ServerIds is not null && !(previous?.ServerIds ?? []).ToHashSet().IsSupersetOf(c.ServerIds)
            && !Api.B(args, "confirmSharing"))
            throw new InvalidDataException("Gemeinsame Zuordnung ausdrücklich bestätigen.");
        if (c.ServerId.Length > 0)
        {
            var server = data.Servers.SingleOrDefault(x => x.Id == c.ServerId)
                ?? throw new InvalidDataException("Server wurde nicht gefunden.");
            if (c.RepositoryId.Length > 0 && !server.Repositories.Any(r => r.Id == c.RepositoryId))
                throw new InvalidDataException("Repository gehört nicht zum ausgewählten Server.");
        }
        if (Api.B(args, "removeTotp"))
        {
            if (!string.IsNullOrEmpty(c.Totp)) throw new InvalidDataException("TOTP entweder ersetzen oder entfernen.");
            c.Totp = null;
        }
        else if (string.IsNullOrEmpty(c.Totp)) c.Totp = previous?.Totp;
        // Never accept history supplied by a form, including stale snapshot data.
        c.PasswordHistory = null;
        if (previous?.Kind == "password" && c.Kind == "password" && !Api.B(args, "clearHistory"))
        {
            c.PasswordHistory = previous.PasswordHistory;
            if (c.Secret != previous.Secret)
            {
                var history = c.PasswordHistory ?? [];
                var now = Math.Max(DateTimeOffset.UtcNow.ToUnixTimeMilliseconds(), (history.FirstOrDefault()?.ReplacedAt ?? 0) + 1);
                c.PasswordHistory = [new(previous.Secret, now), ..history.Take(HistoryLimit - 1)];
            }
        }
        if (i < 0) data.Credentials.Add(c);
        else data.Credentials[i] = c;
        RdpProfiles.Check(data, clearInvalid: true);
        return c.Id;
    }

    internal static string Reveal(Credential credential, JsonElement args)
    {
        if (!args.TryGetProperty("replacedAt", out var stamp)) return credential.Secret;
        return credential.PasswordHistory?.FirstOrDefault(v => v.ReplacedAt == stamp.GetInt64())?.Secret
            ?? throw new InvalidDataException("Dieser Verlaufseintrag ist nicht mehr verfügbar.");
    }
}

// RFC 6238. Decode only for validation or a user-requested code, never during snapshot rendering.
internal static class Authenticator
{
    internal sealed record Code(string Value, long ValidUntil);
    static InvalidDataException Invalid() => new("TOTP benötigt einen gültigen Base32-Schlüssel oder eine otpauth://totp-Adresse.");
    internal static void Validate(string value) => _ = Parse(value, null);
    internal static Code At(string? value, long seconds) => Parse(value ?? throw Invalid(), seconds)!;

    static Code? Parse(string value, long? seconds)
    {
        if (value.Length is < 1 or > 4096) throw Invalid();
        string secret = value.Trim(), algorithm = "SHA1";
        int digits = 6, period = 30;
        if (secret.StartsWith("otpauth://", StringComparison.OrdinalIgnoreCase))
        {
            if (!Uri.TryCreate(secret, UriKind.Absolute, out var uri) || uri.Host != "totp"
                || uri.UserInfo.Length != 0 || !uri.IsDefaultPort || uri.Fragment.Length != 0)
                throw Invalid();
            var fields = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
            foreach (var pair in uri.Query.TrimStart('?').Split('&'))
            {
                var parts = pair.Split('=', 2);
                if (parts.Length != 2 || !fields.TryAdd(Uri.UnescapeDataString(parts[0]), Uri.UnescapeDataString(parts[1])))
                    throw Invalid();
            }
            secret = fields.GetValueOrDefault("secret", "");
            algorithm = fields.GetValueOrDefault("algorithm", "SHA1").ToUpperInvariant();
            if (algorithm is not ("SHA1" or "SHA256" or "SHA512")
                || !int.TryParse(fields.GetValueOrDefault("digits", "6"), NumberStyles.None, CultureInfo.InvariantCulture, out digits)
                || digits is not (6 or 7 or 8)
                || !int.TryParse(fields.GetValueOrDefault("period", "30"), NumberStyles.None, CultureInfo.InvariantCulture, out period)
                || period is < 10 or > 300)
                throw Invalid();
        }
        Span<byte> key = stackalloc byte[512];
        Span<byte> mac = stackalloc byte[64];
        try
        {
            int bits = 0, n = 0, buffer = 0, padding = 0, chars = 0;
            foreach (var symbol in secret)
            {
                if (symbol is ' ' or '-') continue;
                if (symbol == '=') { padding++; continue; }
                int index = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567".IndexOf(char.ToUpperInvariant(symbol));
                if (index < 0 || padding != 0 || !char.IsAscii(symbol)) throw Invalid();
                buffer = (buffer << 5) | index;
                bits += 5; chars++;
                if (bits < 8) continue;
                if (n == key.Length) throw Invalid();
                bits -= 8;
                key[n++] = (byte)(buffer >> bits);
                buffer &= (1 << bits) - 1;
            }
            if (n < 10 || bits >= 5 || buffer != 0 || padding > 6 || padding > 0 && (chars + padding) % 8 != 0)
                throw Invalid();
            if (!seconds.HasValue) return null;
            Span<byte> counter = stackalloc byte[8];
            BinaryPrimitives.WriteInt64BigEndian(counter, seconds.Value / period);
            int length = algorithm switch
            {
                "SHA256" => HMACSHA256.HashData(key[..n], counter, mac),
                "SHA512" => HMACSHA512.HashData(key[..n], counter, mac),
                _ => HMACSHA1.HashData(key[..n], counter, mac),
            };
            var offset = mac[length - 1] & 15;
            var binary = BinaryPrimitives.ReadInt32BigEndian(mac[offset..]) & int.MaxValue;
            var number = binary % (digits == 8 ? 100000000 : digits == 7 ? 10000000 : 1000000);
            return new(number.ToString("D" + digits, CultureInfo.InvariantCulture), seconds.Value + period - seconds.Value % period);
        }
        finally
        {
            CryptographicOperations.ZeroMemory(key);
            CryptographicOperations.ZeroMemory(mac);
        }
    }
}
