using System.Net;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using Org.BouncyCastle.Crypto.Digests;
using Org.BouncyCastle.Crypto.Parameters;
using Org.BouncyCastle.Crypto.Signers;

namespace Organizer;

public sealed class Updates(Workspace workspace)
{
    public const string Feed = "https://stickelbroeck.com/updates/it-organizer-pro/native.json";
    public const string PublicKey = "RWSbjDZ6jskBvBmclv/BfBliaeYlXm2ViIplpmVO3lNQVMfSMEs7gZSg";
    public static readonly string Current = typeof(Updates).Assembly.GetName().Version!.ToString(3);
    readonly SemaphoreSlim gate = new(1);
    JsonElement? pending;

    static HttpClient Client() =>
        new(new HttpClientHandler { AllowAutoRedirect = false })
        {
            Timeout = TimeSpan.FromMinutes(5),
        };

    static async Task<byte[]> Get(HttpClient client, string url, int max, CancellationToken token)
    {
        using var response = await client.GetAsync(
            url,
            HttpCompletionOption.ResponseHeadersRead,
            token
        );
        response.EnsureSuccessStatusCode();
        if (response.Content.Headers.ContentLength > max)
            throw new InvalidDataException("Download ist zu groß.");
        await using var stream = await response.Content.ReadAsStreamAsync(token);
        using var result = new MemoryStream();
        var buffer = new byte[65536];
        int count;
        while ((count = await stream.ReadAsync(buffer, token)) > 0)
        {
            if (result.Length + count > max)
                throw new InvalidDataException("Download überschreitet das Größenlimit.");
            result.Write(buffer, 0, count);
        }
        return result.ToArray();
    }

    public static bool TrustedUrl(string url) =>
        Uri.TryCreate(url, UriKind.Absolute, out var u)
        && u.Scheme == "https"
        && u.Host == "stickelbroeck.com"
        && u.Port == 443
        && u.UserInfo.Length == 0
        && u.Query.Length == 0
        && u.Fragment.Length == 0
        && u.AbsolutePath.StartsWith("/downloads/it-organizer-pro/")
        && !u.AbsolutePath.Contains('%');

    public static void Verify(byte[] bytes, string signature, string publicKey = PublicKey)
    {
        var lines = signature.Replace("\r", "").TrimEnd('\n').Split('\n');
        if (
            lines.Length != 4
            || !lines[0].StartsWith("untrusted comment: ")
            || !lines[2].StartsWith("trusted comment: ")
        )
            throw new InvalidDataException("Ungültiges Signaturformat.");
        var pub = Convert.FromBase64String(publicKey);
        var sig = Convert.FromBase64String(lines[1]);
        var global = Convert.FromBase64String(lines[3]);
        if (
            pub.Length != 42
            || pub[0] != 'E'
            || pub[1] != 'd'
            || sig.Length != 74
            || sig[0] != 'E'
            || sig[1] != 'D'
            || !sig.AsSpan(2, 8).SequenceEqual(pub.AsSpan(2, 8))
            || global.Length != 64
        )
            throw new InvalidDataException("Signaturschlüssel oder Algorithmus stimmt nicht.");
        var digest = new Blake2bDigest(512);
        digest.BlockUpdate(bytes, 0, bytes.Length);
        var hash = new byte[64];
        digest.DoFinal(hash, 0);
        var key = new Ed25519PublicKeyParameters(pub, 10);
        bool Check(byte[] message, byte[] signed)
        {
            var verifier = new Ed25519Signer();
            verifier.Init(false, key);
            verifier.BlockUpdate(message, 0, message.Length);
            return verifier.VerifySignature(signed);
        }
        var raw = sig[10..];
        if (
            !Check(hash, raw)
            || !Check(raw.Concat(Encoding.UTF8.GetBytes(lines[2][17..])).ToArray(), global)
        )
            throw new InvalidDataException("Digitale Signatur ist ungültig.");
    }

    public static string Platform =>
        (
            OperatingSystem.IsLinux() ? "linux"
            : OperatingSystem.IsWindows() ? "windows"
            : "macos"
        )
        + "-"
        + RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();

    public async Task<object> Check()
    {
        if (!await gate.WaitAsync(0))
            throw new InvalidOperationException("Update-Prüfung läuft bereits.");
        try
        {
            pending = null;
            using var client = Client();
            using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(25));
            byte[] bytes;
            try
            {
                bytes = await Get(client, Feed, 262144, timeout.Token);
            }
            catch (HttpRequestException e) when (e.StatusCode == HttpStatusCode.NotFound)
            {
                return new
                {
                    available = false,
                    message = "Für die native Ausgabe wurde noch kein Update veröffentlicht.",
                    current = Current,
                };
            }
            var signature = Encoding.UTF8.GetString(
                await Get(client, Feed + ".minisig", 16000, timeout.Token)
            );
            Verify(bytes, signature);
            using var doc = JsonDocument.Parse(bytes);
            var root = doc.RootElement;
            if (Api.S(root, "format") != "it-organizer-native-update-v1")
                throw new InvalidDataException("Update gehört nicht zur nativen App.");
            var version = Api.S(root, "version");
            if (!Version.TryParse(version, out var next) || next <= Version.Parse(Current))
                return new
                {
                    available = false,
                    message = "Die installierte Ausgabe ist aktuell.",
                    current = Current,
                };
            if (!root.GetProperty("platforms").TryGetProperty(Platform, out var artifact))
                return new
                {
                    available = false,
                    message = "Für dieses System liegt noch kein passendes Paket vor.",
                    current = Current,
                };
            if (
                !TrustedUrl(Api.S(artifact, "url"))
                || !System.Text.RegularExpressions.Regex.IsMatch(
                    Api.S(artifact, "sha256"),
                    "^[a-fA-F0-9]{64}$"
                )
                || artifact.GetProperty("size").GetInt64() is <= 0 or > 536870912
            )
                throw new InvalidDataException("Update-Paket ist ungültig.");
            pending = JsonSerializer.SerializeToElement(new { version, artifact });
            return new
            {
                available = true,
                fileName = Path.GetFileName(new Uri(Api.S(artifact, "url")).AbsolutePath),
                version,
                notes = Api.S(root, "notes"),
                current = Current,
            };
        }
        finally
        {
            gate.Release();
        }
    }

    public async Task<object> Download(string path)
    {
        if (!await gate.WaitAsync(0))
            throw new InvalidOperationException("Update-Vorgang läuft bereits.");
        try
        {
            var release =
                pending ?? throw new InvalidOperationException("Zuerst nach Updates suchen.");
            var artifact = release.GetProperty("artifact");
            var generation = workspace.Generation;
            using var client = Client();
            var bytes = await Get(
                client,
                Api.S(artifact, "url"),
                536870912,
                CancellationToken.None
            );
            if (
                bytes.LongLength != artifact.GetProperty("size").GetInt64()
                || !Convert
                    .ToHexString(SHA256.HashData(bytes))
                    .Equals(Api.S(artifact, "sha256"), StringComparison.OrdinalIgnoreCase)
            )
                throw new InvalidDataException(
                    "Update wurde verändert oder unvollständig geladen."
                );
            if (!workspace.Unlocked || workspace.Generation != generation)
                throw new InvalidOperationException("APP_LOCKED");
            CryptoStore.WriteAtomic(path, bytes);
            if (
                !OperatingSystem.IsWindows()
                && !path.EndsWith(".tar.gz", StringComparison.OrdinalIgnoreCase)
            )
                CryptoStore.Private(path);
            return new
            {
                path,
                verified = true,
                version = Api.S(release, "version"),
                message = "Paket wurde anhand des signierten Manifests geprüft. App schließen und heruntergeladenes Paket installieren.",
            };
        }
        finally
        {
            gate.Release();
        }
    }
}
