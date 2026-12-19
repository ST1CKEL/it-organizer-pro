using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using Organizer.Team;

namespace Organizer;

public sealed partial class Workspace
{
    static ReadOnlySpan<byte> TeamFileMagic => "ITOPTM01"u8;
    const int TeamFileHeader = 8 + 12 + 16; // Format, nonce, authentication tag.
    static int TeamFileLimit(string suffix) =>
        suffix.StartsWith(".draft-", StringComparison.Ordinal) ? 41_000_000 : 56_000_000;

    byte[] ReadTeamBytes(TeamProfile profile, string suffix)
    {
        var path = TeamPath(profile.Id, suffix);
        CryptoStore.SafePath(path);
        using var stream = File.OpenRead(path);
        long length = stream.Length;
        if (length <= 0 || length > TeamFileLimit(suffix) + TeamFileHeader)
            throw new InvalidDataException("Lokale Teamdatei ist leer oder zu groß.");
        var file = new byte[(int)length];
        stream.ReadExactly(file);
        return file;
    }

    // The local profile identity survives master changes and recovery from .previous.
    // The service only has its public recipient. Bind each file to its exact cache
    // hash or outbox operation, in addition to the per-profile key.
    static AesGcm TeamFileCipher(TeamProfile profile)
    {
        var secret = Encoding.UTF8.GetBytes(profile.Identity);
        Span<byte> key = stackalloc byte[32];
        try
        {
            HKDF.DeriveKey(HashAlgorithmName.SHA256, secret, key, profile.Id.ToByteArray(), "IT-Organizer/team-files/v1"u8);
            return new AesGcm(key, 16);
        }
        finally
        {
            CryptographicOperations.ZeroMemory(key);
            CryptographicOperations.ZeroMemory(secret);
        }
    }

    void SealTeamFile(TeamProfile profile, string suffix, byte[] plain)
    {
        if (plain.Length > TeamFileLimit(suffix)) throw new InvalidDataException("Lokale Teamdatei ist zu groß.");
        var file = new byte[TeamFileHeader + plain.Length];
        TeamFileMagic.CopyTo(file);
        var nonce = file.AsSpan(8, 12);
        RandomNumberGenerator.Fill(nonce);
        using var cipher = TeamFileCipher(profile);
        cipher.Encrypt(nonce, plain, file.AsSpan(TeamFileHeader), file.AsSpan(20, 16), Encoding.ASCII.GetBytes(suffix));
        CryptoStore.WriteAtomic(TeamPath(profile.Id, suffix), file);
    }

    // Old cache/base files are JSON with an age-encrypted payload but clear
    // membership metadata. Older drafts are raw age ciphertext without any
    // local operation binding. Keep filenames and plaintext hashes stable. Each
    // atomic replacement can be retried if the root upgrade was interrupted.
    void SealTeamFiles(WorkspaceStore next)
    {
        foreach (var profile in next.Teams.Where(p => !p.SealedTeamFiles))
        {
            foreach (var suffix in TeamFileSuffixes(profile))
            {
                if (!File.Exists(TeamPath(profile.Id, suffix))) continue;
                var bytes = ReadTeamBytes(profile, suffix);
                try
                {
                    if (!bytes.AsSpan().StartsWith(TeamFileMagic))
                        SealTeamFile(profile, suffix, bytes);
                }
                finally { CryptographicOperations.ZeroMemory(bytes); }
            }
            profile.SealedTeamFiles = true;
        }
    }

    void WriteTeamState(TeamProfile profile, TeamState state, TeamPending? pending = null)
    {
        var plain = JsonSerializer.SerializeToUtf8Bytes(state, TeamJson.Options);
        try
        {
            if (pending is null) profile.CacheHash = Convert.ToHexStringLower(SHA256.HashData(plain));
            SealTeamFile(profile, pending is null ? CacheSuffix(profile) : OutboxSuffix(pending, "base"), plain);
        }
        finally { CryptographicOperations.ZeroMemory(plain); }
    }

    byte[] OpenTeamFile(TeamProfile profile, string suffix)
    {
        var file = ReadTeamBytes(profile, suffix);
        // Only a legacy recovery root may still reference unwrapped files.
        if (!file.AsSpan().StartsWith(TeamFileMagic))
        {
            if (!profile.SealedTeamFiles && file.Length <= TeamFileLimit(suffix)) return file;
            throw new InvalidDataException("Ungültige lokale Teamdatei.");
        }
        if (file.Length <= TeamFileHeader) throw new InvalidDataException("Unvollständige lokale Teamdatei.");
        var plain = new byte[file.Length - TeamFileHeader];
        try
        {
            using var cipher = TeamFileCipher(profile);
            cipher.Decrypt(file.AsSpan(8, 12), file.AsSpan(TeamFileHeader), file.AsSpan(20, 16), plain,
                Encoding.ASCII.GetBytes(suffix));
            return plain;
        }
        catch (CryptographicException error)
        {
            CryptographicOperations.ZeroMemory(plain);
            throw new InvalidDataException("Die lokale Teamdatei wurde verändert oder gehört zu einem anderen Vorgang.", error);
        }
    }

    TeamState ReadTeamState(TeamProfile profile, TeamPending? pending = null)
    {
        var suffix = pending is null ? CacheSuffix(profile) : OutboxSuffix(pending, "base");
        var plain = OpenTeamFile(profile, suffix);
        try
        {
            if (pending is null && profile.CacheHash.Length != 0
                && Convert.ToHexStringLower(SHA256.HashData(plain)) != profile.CacheHash)
                throw new InvalidDataException("Die Offline-Kopie wurde verändert.");
            var state = JsonSerializer.Deserialize<TeamState>(plain, TeamJson.Options)
                ?? throw new InvalidDataException("Lokaler Teamstand fehlt.");
            ValidateTeamState(profile, state);
            if (pending is not null && state.Revision != pending.BaseRevision)
                throw new InvalidDataException("Der Ausgangsstand passt nicht zum offenen Vorgang.");
            return state;
        }
        finally { CryptographicOperations.ZeroMemory(plain); }
    }
}
