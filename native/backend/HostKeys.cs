using Renci.SshNet;
using Renci.SshNet.Common;

namespace Organizer;

/// <summary>
/// Applies a confirmed host key to an SSH connection. Besides the fingerprint, a pin can record the
/// host key algorithm that was negotiated when it was confirmed. The connection then offers only that
/// algorithm family, so a server that also holds keys of other types (or a library update that changes
/// the preferred order) still presents the confirmed key instead of one that looks like an attack.
/// </summary>
public static class HostKeys
{
    static readonly string[] RsaFamily = ["rsa-sha2-512", "rsa-sha2-256", "ssh-rsa"];

    public static bool ValidAlgorithm(string? algorithm) =>
        algorithm is null
        || System.Text.RegularExpressions.Regex.IsMatch(algorithm, "^[a-z0-9][a-z0-9@.+-]{0,63}$");

    static bool SameFamily(string candidate, string pinned) =>
        candidate == pinned || RsaFamily.Contains(candidate) && RsaFamily.Contains(pinned);

    /// <summary>Restricts the offered host key algorithms to the pinned family, if it is known and supported.</summary>
    public static void Restrict(ConnectionInfo connection, HostPin pin)
    {
        if (pin.Algorithm is not { } pinned)
            return;
        var algorithms = connection.HostKeyAlgorithms;
        var other = algorithms.Keys.Where(name => !SameFamily(name, pinned)).ToList();
        // An algorithm this SSH.NET version no longer offers: keep the default list; the fingerprint still decides.
        if (other.Count == algorithms.Count)
            return;
        foreach (var name in other)
            algorithms.Remove(name);
    }

    public static void Trust(HostKeyEventArgs e, HostPin pin) =>
        e.CanTrust = pin.Fingerprint == "SHA256:" + e.FingerPrintSHA256;

    public static void Apply(BaseClient client, HostPin pin)
    {
        Restrict(client.ConnectionInfo, pin);
        client.HostKeyReceived += (_, e) => Trust(e, pin);
    }
}
