using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

namespace Organizer;

public static class KeyDerivationTests
{
    // Build an old-format file independently of the current writer.
    internal static byte[] Legacy(WorkspaceData data, string passphrase)
    {
        var salt = RandomNumberGenerator.GetBytes(32);
        var key = Rfc2898DeriveBytes.Pbkdf2(passphrase, salt, 600_000, HashAlgorithmName.SHA256, 32);
        var json = JsonSerializer.SerializeToNode(data, Json.Options)!;
        json["settings"]!["backupPassphrase"] = "retired-automatic-password";
        var plain = JsonSerializer.SerializeToUtf8Bytes(json);
        try
        {
            var nonce = RandomNumberGenerator.GetBytes(12);
            var cipher = new byte[plain.Length];
            var tag = new byte[16];
            using var aes = new AesGcm(key, 16);
            aes.Encrypt(nonce, plain, cipher, tag, Encoding.UTF8.GetBytes(CryptoStore.Format + ":1"));
            return JsonSerializer.SerializeToUtf8Bytes(new
            {
                format = CryptoStore.Format, version = 1, iterations = 600_000, salt, nonce, ciphertext = cipher, tag,
            });
        }
        finally
        {
            CryptographicOperations.ZeroMemory(key);
            CryptographicOperations.ZeroMemory(plain);
        }
    }

    public static async Task Run()
    {
        using var root = new TemporaryDirectory();
        const string master = "kdf-upgrade-passphrase-🔐";
        const string marker = "protected-catalog-marker";
        int count = 0;
        void Check(bool value, string name)
        {
            if (!value) throw new Exception("TEST FAILED: " + name);
            count++;
            Console.WriteLine("PASS " + name);
        }
        void Reject(Action action, string name)
        {
            try { action(); }
            catch (InvalidDataException) { Check(true, name); return; }
            throw new Exception("TEST FAILED: " + name);
        }

        using var workspace = new Workspace(Path.Combine(root.Path, "vault"));
        Reject(() => workspace.Unlock("only-14-digits", true), "new masters require at least 15 characters");
        Reject(() => workspace.Unlock(new string(' ', 20), true), "whitespace-only master rejected");
        var data = new WorkspaceData { Servers = [new Server { Name = marker, Host = "192.0.2.30" }] };
        var legacy = Legacy(data, master);
        CryptoStore.WriteAtomic(workspace.FilePath, legacy);
        Check(CryptoStore.LegacyHeader(workspace.FilePath), "legacy vault prompts for migration before unlocking");
        Reject(() => workspace.Unlock("wrong", false), "legacy upgrade requires authentication");
        Check(File.ReadAllBytes(workspace.FilePath).SequenceEqual(legacy), "failed unlock leaves old vault untouched");
        workspace.Unlock(master, false);
        Check(!CryptoStore.LegacyHeader(workspace.FilePath), "migration prompt stops after successful conversion");
        var vault = CryptoStore.Read(workspace.FilePath);
        Check(vault is { Version: 2, Purpose: "vault", Iterations: 3,
                WrappedKey: { Kdf: "argon2id-v19", MemoryKiB: 65536, Parallelism: 4, Ciphertext.Length: 32 } }
            && CryptoStore.Read(workspace.FilePath + ".previous").Version == 2,
            "master unlock upgrades the old PBKDF2 vault and recovery copy to Argon2id");
        Check(workspace.Clone().Servers.Single().Name == marker && workspace.Clone().Settings.BackupPassphrase == ""
            && !Json.Write(workspace.Clone()).Contains("backupPassphrase"), "upgrade keeps data and retires separate backup passwords");
        var backup = Path.Combine(root.Path, "portable.itbackup");
        Reject(() => workspace.ManualBackup(backup, "unrelated-password", "local"),
            "an alternate backup passphrase cannot replace the master");
        workspace.ManualBackup(backup, "", "local");
        var portable = CryptoStore.Read(backup);
        var key = CryptoStore.Derive(master, vault);
        var recovered = CryptoStore.Derive(master, portable);
        try
        {
            Check(portable.Purpose == "backup" && key.SequenceEqual(recovered)
                && !portable.Nonce.SequenceEqual(vault.Nonce) && !portable.WrappedKey!.Ciphertext.SequenceEqual(key),
                "backup carries a master-wrapped random key and a fresh authenticated payload");
            foreach (var path in new[] { workspace.FilePath, workspace.FilePath + ".previous", backup })
            {
                var text = File.ReadAllText(path);
                Check(!text.Contains(master) && !text.Contains(marker) && !text.Contains("retired-automatic-password")
                    && !text.Contains(Convert.ToBase64String(key)), "no cleartext master, key or data in " + Path.GetFileName(path));
            }
            Reject(() => CryptoStore.Decrypt(portable with { Purpose = "vault" }, key),
                "backup cannot be relabeled as the local vault");
            var changed = Json.Clone(portable);
            changed.WrappedKey!.Tag[0] ^= 1;
            Reject(() => CryptoStore.Derive(master, changed), "tampered wrapped key rejected");
            Reject(() => CryptoStore.Decrypt(changed, key), "device unlock also authenticates wrapping metadata");
            await workspace.Connected(data.Servers[0].Id, "SSH", Task.FromResult<object>(new { sessionId = "test" }));
            workspace.ChangePassword(master, master + "-new");
            Check(JsonSerializer.SerializeToElement(workspace.Snapshot(), Json.Options).GetProperty("recent").GetArrayLength() == 1,
                "rotating the master preserves the encrypted list of recent connections");
            var rotated = CryptoStore.Read(workspace.FilePath);
            var fresh = CryptoStore.Derive(master + "-new", rotated);
            try
            {
                Check(!fresh.SequenceEqual(key) && !vault.Salt.SequenceEqual(rotated.Salt),
                    "master change rotates the random key and salt");
            }
            finally { CryptographicOperations.ZeroMemory(fresh); }
            Reject(() => CryptoStore.Decrypt(rotated, key), "former data key no longer decrypts current vault");
        }
        finally
        {
            CryptographicOperations.ZeroMemory(key);
            CryptographicOperations.ZeroMemory(recovered);
        }

        using (var old = new Workspace(Path.Combine(root.Path, "short-master")))
        {
            const string earlier = "12-character";
            CryptoStore.WriteAtomic(old.FilePath, Legacy(data, earlier));
            var previous = Legacy(data, master);
            CryptoStore.WriteAtomic(old.FilePath + ".previous", previous);
            old.Unlock(earlier, false);
            Check(File.ReadAllBytes(old.FilePath + ".previous").SequenceEqual(previous),
                "upgrade leaves a replaced workspace under its original master intact");
            old.Lock();
            old.Unlock(earlier, false);
            Check(old.Clone().Servers.Single().Name == marker, "previously valid shorter passphrases survive migration");
        }
        var file = Path.Combine(root.Path, "invalid.itvault");
        foreach (var invalid in new[]
        {
            vault with { Iterations = 2 }, vault with { Iterations = int.MaxValue },
            vault with { WrappedKey = vault.WrappedKey! with { MemoryKiB = int.MaxValue } },
            vault with { WrappedKey = vault.WrappedKey! with { Parallelism = 1 } },
            vault with { WrappedKey = null }, vault with { Version = 1, Iterations = 600000 },
            vault with { Version = 1, WrappedKey = null, Purpose = null, Iterations = 599999 },
            vault with { Version = 1, WrappedKey = null, Purpose = null, Iterations = 10000001 },
        })
        {
            File.WriteAllText(file, Json.Write(invalid));
            Reject(() => CryptoStore.Read(file), "invalid or excessive KDF parameters rejected before use");
        }

        using var target = new Workspace(Path.Combine(root.Path, "clean-device"));
        var api = new Api(target);
        Task<object?> Call(string method, object args) => api.Call(method, JsonSerializer.SerializeToElement(args));
        var preview = JsonSerializer.SerializeToElement(await Call("preview-backup", new { path = backup, password = master }));
        await Call("restore-backup", new { id = preview.GetProperty("id"), password = master, confirmed = true });
        target.Unlock(master, false);
        Check(target.Clone().Servers.Single().Name == marker && !File.Exists(target.DeviceFile)
            && !CryptoStore.Read(target.FilePath).Salt.SequenceEqual(portable.Salt),
            "backup alone plus original master restores on a clean device with new local protection");
        File.WriteAllBytes(file, legacy);
        await Call("preview-backup", new { path = file, password = master });
        Check(File.ReadAllBytes(file).SequenceEqual(legacy), "old backups remain readable without modification");
        for (int i = 0; i < 3; i++)
        {
            try { await Call("preview-backup", new { path = backup, password = "wrong" }); throw new Exception("Wrong password accepted"); }
            catch (InvalidDataException ex) when (ex.Message == CryptoStore.AuthenticationError) { }
        }
        try { await Call("preview-backup", new { path = backup, password = master }); throw new Exception("No delay"); }
        catch (InvalidOperationException ex) when (ex.Message.Contains("Fehlversuche"))
        { Check(true, "backup preview rate-limits repeated failures"); }
        Console.WriteLine($"{count} key derivation checks passed.");
    }

    sealed class TemporaryDirectory : IDisposable
    {
        internal string Path { get; } = Directory.CreateTempSubdirectory("itop-kdf-").FullName;
        public void Dispose() => Directory.Delete(Path, true);
    }
}
