using System.Text;

namespace Organizer;

/// <summary>Raising CryptoStore.Iterations later must upgrade existing vaults without losing data.</summary>
public static class KeyDerivationTests
{
    public static void Run()
    {
        var root = Path.Combine(Path.GetTempPath(), "itop-kdf-" + Guid.NewGuid().ToString("N"));
        int count = 0;
        void Check(bool value, string name)
        {
            if (!value)
                throw new Exception("TEST FAILED: " + name);
            count++;
            Console.WriteLine("PASS " + name);
        }
        var original = CryptoStore.Iterations;
        try
        {
            const string Passphrase = "kdf-upgrade-passphrase";
            string serverId;
            using (var workspace = new Workspace(Path.Combine(root, "vault")))
            {
                workspace.Unlock(Passphrase, true);
                serverId = workspace.Change(d =>
                {
                    var server = new Server { Name = "Ableitung", Host = "192.0.2.30" };
                    d.Servers.Add(server);
                    return server.Id;
                });
                workspace.Lock();
                Check(CryptoStore.Read(workspace.FilePath).Iterations == original, "vault records the iterations it was written with");

                // A later release raises the work factor.
                CryptoStore.Iterations = original + 50_000;
                workspace.Unlock(Passphrase, false);
                Check(CryptoStore.Read(workspace.FilePath).Iterations == original + 50_000, "unlock re-encrypts the vault with the raised iterations");
                Check(CryptoStore.Read(workspace.FilePath + ".previous").Iterations == original + 50_000,
                    "recovery copy no longer keeps the weaker derivation");
                workspace.Change(d => { d.Servers.Single(s => s.Id == serverId).Purpose = "nach Upgrade"; return true; });
                workspace.Lock();
                workspace.Unlock(Passphrase, false);
                Check(workspace.Clone().Servers.Single(s => s.Id == serverId).Purpose == "nach Upgrade", "upgraded vault keeps data and accepts later saves");
                workspace.ChangePassword(Passphrase, Passphrase + "-neu");
                workspace.Lock();
                workspace.Unlock(Passphrase + "-neu", false);
                Check(workspace.Clone().Servers.Count == 1, "passphrase change works after an upgrade");
                workspace.Lock();
            }

            var envelope = CryptoStore.Read(Path.Combine(root, "vault", "workspace.itvault"));
            foreach (var (iterations, name) in new[] { (100_000, "weaker than the minimum"), (CryptoStore.MaximumIterations + 1, "above the maximum") })
            {
                var file = Path.Combine(root, $"crafted-{iterations}.itvault");
                File.WriteAllBytes(file, Encoding.UTF8.GetBytes(Json.Write(envelope with { Iterations = iterations })));
                try
                {
                    CryptoStore.Read(file);
                    throw new Exception("TEST FAILED: accepted " + name);
                }
                catch (InvalidDataException)
                {
                    Check(true, $"envelope with iterations {name} rejected before deriving a key");
                }
            }
        }
        finally
        {
            CryptoStore.Iterations = original;
            Directory.Delete(root, true);
        }
        Console.WriteLine($"{count} key derivation checks passed.");
    }
}
