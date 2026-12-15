using System.Security.Cryptography;
using System.Text.Json;

namespace Organizer;

public sealed partial class Workspace
{
    // Private to this installation. No team revision or backup for every login.
    sealed record Visit(string Context, string Id, string Protocol, long Time);
    string RecentFile => Path.Combine(DirectoryPath, "recent.dat");
    string RecentContext => selectedTeam?.Profile.ToString("N") ?? "local";

    List<Visit> Visits(string? id = null, string? protocol = null, bool clear = false)
    {
        Require();
        var derived = HKDF.DeriveKey(HashAlgorithmName.SHA256, key!, 32, salt!, "IT-Organizer/recent/v1"u8.ToArray());
        var visits = new List<Visit>();
        try
        {
            CryptoStore.SafePath(RecentFile);
            using var aes = new AesGcm(derived, 16);
            if (File.Exists(RecentFile) && new FileInfo(RecentFile).Length is > 28 and < 65536)
            {
                var file = File.ReadAllBytes(RecentFile);
                var plain = new byte[file.Length - 28];
                try
                {
                    aes.Decrypt(file.AsSpan(0,12), file.AsSpan(28), file.AsSpan(12,16), plain);
                    visits = JsonSerializer.Deserialize<List<Visit>>(plain, Json.Options) ?? [];
                }
                catch (CryptographicException) { } // Different master key after recovery or rekey.
                catch (JsonException) { }
                finally { CryptographicOperations.ZeroMemory(plain); }
            }
            if (clear || id != null)
            {
                visits.RemoveAll(v => v.Context == RecentContext && (clear || v.Id == id && v.Protocol == protocol));
                if (!clear) visits.Insert(0, new(RecentContext, id!, protocol!, DateTimeOffset.UtcNow.ToUnixTimeSeconds()));
                visits = visits.Take(100).ToList();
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
        }
        catch (Exception e) when (!clear && e is IOException or UnauthorizedAccessException) { }
        finally { CryptographicOperations.ZeroMemory(derived); }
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
