using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using Organizer;
using Organizer.Team;

static partial class NativeTeamTests
{
    static async Task VerifyTeamFileProtection(string root, string helper, string master,
        TeamProfile source, TeamState state, Action<bool, string> check)
    {
        using var workspace = new Workspace(Path.Combine(root, "legacy-team-files"));
        workspace.ConfigureTeamCrypto(helper);
        var api = new Api(workspace);
        Task<object?> Preview(string password) =>
            api.Call("preview-previous", JsonSerializer.SerializeToElement(new { password }));

        var profile = Json.Clone(source);
        profile.SealedTeamFiles = false;
        profile.Pending = new TeamPending { BaseRevision = state.Revision };
        profile.BackupSettings!.BackupPassphrase = "old-automatic-passphrase";
        var metadata = JsonSerializer.SerializeToUtf8Bytes(state, TeamJson.Options);
        profile.CacheHash = Convert.ToHexStringLower(SHA256.HashData(metadata));
        var prefix = Path.Combine(workspace.DirectoryPath, $"team-{profile.Id:N}");
        var cache = prefix + ".cache-" + profile.CacheHash;
        var original = prefix + ".base-" + profile.Pending.OperationId.ToString("N");
        var draft = prefix + ".draft-" + profile.Pending.OperationId.ToString("N");
        CryptoStore.WriteAtomic(cache, metadata);
        CryptoStore.WriteAtomic(original, metadata);
        CryptoStore.WriteAtomic(draft, state.Ciphertext);
        // The predecessor shares the pending base and draft but uses the
        // earlier fixed cache name. Preserve both roots during the upgrade.
        var previous = Json.Clone(profile);
        previous.CacheHash = "";
        var fixedCache = prefix + ".cache";
        CryptoStore.WriteAtomic(fixedCache, metadata);
        var salt = RandomNumberGenerator.GetBytes(32);
        CryptoStore.WriteAtomic(workspace.FilePath, LegacyRoot(profile, master, salt));
        CryptoStore.WriteAtomic(workspace.FilePath + ".previous", LegacyRoot(previous, master, salt));

        await Preview(master);
        check(File.ReadAllBytes(fixedCache).SequenceEqual(metadata), "legacy recovery preview leaves the original files untouched");
        workspace.Unlock(master, false);
        var migrated = Storage(workspace, master).Teams.Single();
        var sealedCache = File.ReadAllBytes(cache);
        var sealedBase = File.ReadAllBytes(original);
        var marker = Encoding.UTF8.GetBytes(state.Name);
        check(migrated.SealedTeamFiles && migrated.BackupSettings!.BackupPassphrase.Length == 0
            && sealedCache.AsSpan().IndexOf(marker) < 0 && sealedBase.AsSpan().IndexOf(marker) < 0
            && !sealedCache.SequenceEqual(sealedBase), "upgrade independently seals team cache and outbox metadata and removes the old backup passphrase");
        await Preview(master);
        var recovered = Storage(workspace, master, ".previous").Teams.Single();
        check(recovered.SealedTeamFiles && recovered.CacheHash == "" && File.ReadAllBytes(fixedCache).AsSpan().IndexOf(marker) < 0,
            "upgraded recovery root retains its own protected fixed-name cache and shared outbox files");
        await workspace.SelectTeam(profile.Id, offline: true);
        check(workspace.Clone().Servers.Single().Name == "Shared fixture", "migrated team cache remains available offline");
        var changed = master + "-changed";
        workspace.ChangePassword(master, changed);
        workspace.Lock();
        await Preview(changed);

        async Task RejectFile(string path, byte[] replacement, string name)
        {
            var saved = File.ReadAllBytes(path);
            CryptoStore.WriteAtomic(path, replacement);
            try { await Preview(changed); throw new Exception("Recovery accepted " + name); }
            catch (InvalidDataException) { check(true, "recovery rejects " + name); }
            finally { CryptoStore.WriteAtomic(path, saved); }
        }
        await RejectFile(cache, metadata, "a plaintext cache after migration");
        await RejectFile(draft, state.Ciphertext, "raw team ciphertext without the local operation binding");
        await RejectFile(original, sealedCache, "a cache substituted for the same team's outbox base");
        sealedBase[^1] ^= 1;
        await RejectFile(original, sealedBase, "tampered team metadata");
        await Preview(changed);
    }

    static byte[] LegacyRoot(TeamProfile profile, string password, byte[] salt)
    {
        var store = new WorkspaceStore { Teams = [profile] };
        var nonce = RandomNumberGenerator.GetBytes(12);
        var tag = new byte[16];
        var plain = JsonSerializer.SerializeToUtf8Bytes(store, Json.Options);
        var cipher = new byte[plain.Length];
        var key = Rfc2898DeriveBytes.Pbkdf2(password, salt, 600_000, HashAlgorithmName.SHA256, 32);
        try
        {
            using var aes = new AesGcm(key, 16);
            aes.Encrypt(nonce, plain, cipher, tag, Encoding.UTF8.GetBytes(CryptoStore.Format + ":1"));
            return JsonSerializer.SerializeToUtf8Bytes(
                new Envelope(CryptoStore.Format, 1, 600_000, salt, nonce, cipher, tag), Json.Options);
        }
        finally
        {
            CryptographicOperations.ZeroMemory(key);
            CryptographicOperations.ZeroMemory(plain);
        }
    }
}
