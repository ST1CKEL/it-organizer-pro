using System.Text.Json;
using Renci.SshNet;

namespace Organizer;

public static class HostKeyTests
{
    public static void Run()
    {
        int count = 0;
        void Check(bool value, string name)
        {
            if (!value)
                throw new Exception("TEST FAILED: " + name);
            count++;
            Console.WriteLine("PASS " + name);
        }
        const string Fingerprint = "SHA256:47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU";
        ConnectionInfo Connection() => new("192.0.2.1", 22, "test", new PasswordAuthenticationMethod("test", "test"));
        HostPin Pin(string? algorithm) => new("192.0.2.1", 22, Fingerprint, 1, algorithm);

        var defaults = Connection().HostKeyAlgorithms.Keys.ToArray();
        Check(defaults.Contains("ssh-ed25519") && defaults.Contains("rsa-sha2-512") && defaults.Length > 3,
            "SSH.NET offers several host key algorithms by default");

        var ed25519 = Connection();
        HostKeys.Restrict(ed25519, Pin("ssh-ed25519"));
        Check(ed25519.HostKeyAlgorithms.Keys.SequenceEqual(["ssh-ed25519"]), "pinned Ed25519 host key restricts negotiation to Ed25519");

        var rsa = Connection();
        HostKeys.Restrict(rsa, Pin("rsa-sha2-256"));
        Check(rsa.HostKeyAlgorithms.Keys.Contains("rsa-sha2-512") && rsa.HostKeyAlgorithms.Keys.Contains("rsa-sha2-256")
            && rsa.HostKeyAlgorithms.Keys.All(name => name is "rsa-sha2-512" or "rsa-sha2-256" or "ssh-rsa"),
            "pinned RSA host key keeps every RSA signature variant of the same key");

        foreach (var (algorithm, name) in new[] { ((string?)null, "older pin without algorithm"), ("future-algorithm@example.org", "unsupported pinned algorithm") })
        {
            var unchanged = Connection();
            HostKeys.Restrict(unchanged, Pin(algorithm));
            Check(unchanged.HostKeyAlgorithms.Keys.SequenceEqual(defaults), name + " keeps the default negotiation");
        }

        var older = JsonSerializer.Serialize(Pin(null), Json.Options);
        Check(!older.Contains("algorithm", StringComparison.OrdinalIgnoreCase), "pin without algorithm is stored exactly as before");
        var restored = JsonSerializer.Deserialize<HostPin>("""{"host":"192.0.2.1","port":22,"fingerprint":"%F","confirmedAt":1}""".Replace("%F", Fingerprint), Json.Options)!;
        Check(restored.Algorithm is null && restored.Fingerprint == Fingerprint, "existing stored pins load without algorithm");
        var roundTrip = JsonSerializer.Deserialize<HostPin>(JsonSerializer.Serialize(Pin("ssh-ed25519"), Json.Options), Json.Options)!;
        Check(roundTrip.Algorithm == "ssh-ed25519", "pinned algorithm survives storage");

        bool Accepted(string? algorithm)
        {
            try { Validation.Check(new WorkspaceData { HostPins = [Pin(algorithm)] }); return true; }
            catch (InvalidDataException) { return false; }
        }
        Check(Accepted(null) && Accepted("ssh-ed25519") && Accepted("ecdsa-sha2-nistp256"), "valid pinned algorithms pass validation");
        Check(!Accepted("ssh ed25519") && !Accepted("") && !Accepted(new string('a', 65)), "malformed pinned algorithms are rejected");
        Console.WriteLine($"{count} host key checks passed.");
    }
}
