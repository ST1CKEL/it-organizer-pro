using System.Security.Cryptography;
using System.Text.Json;

namespace Organizer;

public sealed partial class Workspace
{
    // Private to this installation. No team revision or backup for every login.
    sealed record Visit(string Context, string Id, string Protocol, long Time);
    string RecentFile => Path.Combine(DirectoryPath, "recent.dat");
    string RecentContext => selectedTeam?.Profile.ToString("N") ?? "local";

    static AesGcm RecentCipher(byte[] dataKey, byte[] salt)
    {
        Span<byte> derived = stackalloc byte[32];
        HKDF.DeriveKey(HashAlgorithmName.SHA256, dataKey, derived, salt, "IT-Organizer/recent/v1"u8);
        try { return new AesGcm(derived, 16); }
        finally { CryptographicOperations.ZeroMemory(derived); }
    }

    List<Visit> ReadVisits(AesGcm aes)
    {
        CryptoStore.SafePath(RecentFile);
        if (!File.Exists(RecentFile) || new FileInfo(RecentFile).Length is <= 28 or >= 65536) return [];
        var file = File.ReadAllBytes(RecentFile);
        var plain = new byte[file.Length - 28];
        try
        {
            aes.Decrypt(file.AsSpan(0,12), file.AsSpan(28), file.AsSpan(12,16), plain);
            return JsonSerializer.Deserialize<List<Visit>>(plain, Json.Options) ?? [];
        }
        catch (CryptographicException) { return []; }
        catch (JsonException) { return []; }
        finally { CryptographicOperations.ZeroMemory(plain); }
    }

    void WriteVisits(AesGcm aes, List<Visit> visits)
    {
        var plain = JsonSerializer.SerializeToUtf8Bytes(visits, Json.Options);
        try
        {
            var file = new byte[plain.Length + 28];
            RandomNumberGenerator.Fill(file.AsSpan(0,12));
            aes.Encrypt(file.AsSpan(0,12), plain, file.AsSpan(28), file.AsSpan(12,16));
            CryptoStore.WriteAtomic(RecentFile, file);
        }
        finally { CryptographicOperations.ZeroMemory(plain); }
    }

    List<Visit> Visits(string? id = null, string? protocol = null, bool clear = false)
    {
        Require();
        using var aes = RecentCipher(key!, protection!.Salt);
        var visits = new List<Visit>();
        try
        {
            visits = ReadVisits(aes);
            if (clear || id != null)
            {
                visits.RemoveAll(v => v.Context == RecentContext && (clear || v.Id == id && v.Protocol == protocol));
                if (!clear) visits.Insert(0, new(RecentContext, id!, protocol!, DateTimeOffset.UtcNow.ToUnixTimeSeconds()));
                visits = visits.Take(100).ToList();
                WriteVisits(aes, visits);
            }
        }
        catch (Exception e) when (!clear && e is IOException or UnauthorizedAccessException) { }
        return visits.Where(v => v.Context == RecentContext && data!.Servers.Any(s => s.Id == v.Id && !s.Archived)).Take(12).ToList();
    }

    internal void ClearRecent() { lock (gate) Visits(clear:true); }

    internal async Task<object> Connected(string id, string protocol, Task<object> opening)
    {
        int start = Generation;
        var result = await opening;
        lock (gate)
        {
            if (data != null && generation == start && data.Servers.Any(s => !s.Archived && s.Id == id)
                && JsonSerializer.SerializeToElement(result, Json.Options).TryGetProperty("sessionId", out _))
                Visits(id, protocol);
        }
        return result;
    }
}
