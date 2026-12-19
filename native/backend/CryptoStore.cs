using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using Org.BouncyCastle.Crypto.Generators;
using Org.BouncyCastle.Crypto.Parameters;

namespace Organizer;

public sealed record WrappedKey(
    string Kdf, int MemoryKiB, int Parallelism, byte[] Nonce, byte[] Ciphertext, byte[] Tag
);

// Retain only public wrapping metadata between saves, never the passphrase or its derived key.
internal sealed record KeyProtection(byte[] Salt, int Iterations, WrappedKey WrappedKey);

public sealed record Envelope(
    string Format,
    int Version,
    int Iterations,
    byte[] Salt,
    byte[] Nonce,
    byte[] Ciphertext,
    byte[] Tag,
    WrappedKey? WrappedKey = null,
    string? Purpose = null
);

public static class CryptoStore
{
    public const string Format = "stickelbroeck-it-organizer-aes256gcm";
    internal const string AuthenticationError = "Passphrase stimmt nicht oder die Datei wurde verändert.";
    const string Kdf = "argon2id-v19";
    const int MemoryKiB = 65536, Parallelism = 4;
    internal const int Iterations = 3;

    // Version 1 used PBKDF2 directly. Never accept arbitrary costs from an import.
    static bool ValidHeader(Envelope e) => e.Version switch
    {
        1 => e.WrappedKey is null && e.Purpose is null && e.Iterations is >= 600_000 and <= 10_000_000,
        2 => e.Purpose is "vault" or "backup" or "package" && e.Iterations is >= 3 and <= 10
            && e.WrappedKey is { Kdf: Kdf, MemoryKiB: MemoryKiB, Parallelism: Parallelism,
                Nonce.Length: 12, Ciphertext.Length: 32, Tag.Length: 16 },
        _ => false,
    };

    static byte[] WrappingKey(string passphrase, byte[] salt, int iterations)
    {
        if (passphrase.Length > 2048) throw new InvalidDataException(AuthenticationError);
        var generator = new Argon2BytesGenerator();
        generator.Init(new Argon2Parameters.Builder(Argon2Parameters.Argon2id)
            .WithVersion(Argon2Parameters.Version13).WithSalt(salt).WithIterations(iterations)
            .WithMemoryAsKB(MemoryKiB).WithParallelism(Parallelism).Build());
        var password = Encoding.UTF8.GetBytes(passphrase);
        var wrapping = new byte[32];
        try
        {
            generator.GenerateBytes(password, wrapping);
            return wrapping;
        }
        catch
        {
            CryptographicOperations.ZeroMemory(wrapping);
            throw;
        }
        finally { CryptographicOperations.ZeroMemory(password); }
    }

    static string Header(byte[] salt, int iterations) => FormattableString.Invariant(
        $"{Format}:2:{Kdf}:{MemoryKiB}:{Parallelism}:{iterations}:{Convert.ToBase64String(salt)}");

    static byte[] PayloadContext(Envelope e)
    {
        if (e.Version == 1) return Encoding.ASCII.GetBytes(Format + ":1");
        // Authenticate the full key slot even when the OS supplied the data key directly.
        var slot = e.WrappedKey!;
        return Encoding.ASCII.GetBytes(Header(e.Salt, e.Iterations) + ":" + e.Purpose + ":"
            + Convert.ToBase64String(slot.Nonce) + ":" + Convert.ToBase64String(slot.Ciphertext)
            + ":" + Convert.ToBase64String(slot.Tag));
    }

    internal static KeyProtection Protect(string password, byte[] key)
    {
        var salt = RandomNumberGenerator.GetBytes(32);
        var slot = new WrappedKey(Kdf, MemoryKiB, Parallelism, RandomNumberGenerator.GetBytes(12), new byte[32], new byte[16]);
        var wrapping = WrappingKey(password, salt, Iterations);
        try
        {
            using var aes = new AesGcm(wrapping, 16);
            aes.Encrypt(slot.Nonce, key, slot.Ciphertext, slot.Tag, Encoding.ASCII.GetBytes(Header(salt, Iterations)));
            return new(salt, Iterations, slot);
        }
        finally { CryptographicOperations.ZeroMemory(wrapping); }
    }

    public static byte[] Derive(string passphrase, Envelope e)
    {
        if (e.Format != Format || !ValidHeader(e) || e.Salt is not { Length: 32 })
            throw new InvalidDataException("Unbekannte Schlüsselableitung.");
        if (e.Version == 1)
            return Rfc2898DeriveBytes.Pbkdf2(passphrase, e.Salt, e.Iterations, HashAlgorithmName.SHA256, 32);
        return Unwrap(passphrase, new(e.Salt, e.Iterations, e.WrappedKey!));
    }

    internal static byte[] Unwrap(string passphrase, KeyProtection protection)
    {
        var slot = protection.WrappedKey;
        var wrapping = WrappingKey(passphrase, protection.Salt, protection.Iterations);
        var key = new byte[32];
        try
        {
            using var aes = new AesGcm(wrapping, 16);
            aes.Decrypt(slot.Nonce, slot.Ciphertext, slot.Tag, key,
                Encoding.ASCII.GetBytes(Header(protection.Salt, protection.Iterations)));
            return key;
        }
        catch (CryptographicException)
        {
            CryptographicOperations.ZeroMemory(key);
            throw new InvalidDataException(AuthenticationError);
        }
        finally { CryptographicOperations.ZeroMemory(wrapping); }
    }

    internal static byte[] EncryptStore(WorkspaceStore store, byte[] key, KeyProtection protection)
    {
        store.Check();
        return store.NativeV3 || store.Teams.Count > 0
            ? EncryptObject(store, key, protection, "vault")
            : EncryptObject(store.Local, key, protection, "vault");
    }

    static byte[] EncryptObject<T>(T data, byte[] key, KeyProtection protection, string purpose)
    {
        var plain = JsonSerializer.SerializeToUtf8Bytes(data, Json.Options);
        try
        {
            if (plain.Length > 40_000_000)
                throw new InvalidDataException("Arbeitsbereich überschreitet 40 MB.");
            var envelope = new Envelope(Format, 2, protection.Iterations, protection.Salt,
                RandomNumberGenerator.GetBytes(12), new byte[plain.Length], new byte[16], protection.WrappedKey, purpose);
            using var aes = new AesGcm(key, 16);
            aes.Encrypt(envelope.Nonce, plain, envelope.Ciphertext, envelope.Tag, PayloadContext(envelope));
            return JsonSerializer.SerializeToUtf8Bytes(envelope, Json.Options);
        }
        finally { CryptographicOperations.ZeroMemory(plain); }
    }

    public static byte[] JsonSerializerBytes(WorkspaceData data) =>
        Encoding.UTF8.GetBytes(Json.Write(data));

    // A small hint for the lock screen. Actual unlock always validates the entire envelope.
    internal static bool LegacyHeader(string path)
    {
        if (!File.Exists(path)) return false;
        try
        {
            SafePath(path);
            using var stream = File.OpenRead(path);
            Span<byte> header = stackalloc byte[512];
            var reader = new Utf8JsonReader(header[..stream.Read(header)], isFinalBlock: false, state: default);
            while (reader.Read())
                if (reader.TokenType == JsonTokenType.PropertyName && reader.ValueTextEquals("version"u8))
                    return reader.Read() && reader.TokenType == JsonTokenType.Number && reader.TryGetInt32(out var v) && v == 1;
        }
        catch (Exception error) when (error is JsonException or IOException or UnauthorizedAccessException) { }
        return false;
    }

    public static Envelope Read(string path) => Read(path, userSelected: false);

    /// <param name="userSelected">The person picked this file to import; see <see cref="UserFile"/>.</param>
    public static Envelope Read(string path, bool userSelected)
    {
        if (userSelected)
            path = UserFile(path);
        else
            SafePath(path);
        if (new FileInfo(path).Length is <= 0 or > 64_000_000)
            throw new InvalidDataException("Datei ist zu groß.");
        var e = Json.Read<Envelope>(File.ReadAllText(path));
        if (
            e.Format != Format
            || !ValidHeader(e)
            || e.Salt is null
            || e.Nonce is null
            || e.Tag is null
            || e.Ciphertext is null
            || e.Salt.Length != 32
            || e.Nonce.Length != 12
            || e.Tag.Length != 16
            || e.Ciphertext.Length > 40_000_000
        )
            throw new InvalidDataException("Unbekanntes oder beschädigtes Sicherungsformat.");
        return e;
    }

    public static WorkspaceData Decrypt(Envelope e, byte[] key) => DecryptStore(e, key).Local;

    public static WorkspaceStore DecryptStore(Envelope e, byte[] key)
    {
        var plain = new byte[e.Ciphertext.Length];
        try
        {
            using var aes = new AesGcm(key, 16);
            aes.Decrypt(e.Nonce, e.Ciphertext, e.Tag, plain, PayloadContext(e));
            using var document = System.Text.Json.JsonDocument.Parse(plain);
            if (document.RootElement.TryGetProperty("version", out var version) && version.GetInt32() == 3)
            {
                var store = System.Text.Json.JsonSerializer.Deserialize<WorkspaceStore>(plain, Json.Options)
                    ?? throw new InvalidDataException("Lokaler Arbeitsbereichsspeicher fehlt.");
                store.Check();
                store.NativeV3 = true;
                return store;
            }
            var d = System.Text.Json.JsonSerializer.Deserialize<WorkspaceData>(plain, Json.Options)
                ?? throw new InvalidDataException("Arbeitsbereich fehlt.");
            if (d.Version == 1)
            {
                d.Version = 2;
                d.MigratedFromV1 = true;
            }
            Validation.Check(d);
            return new WorkspaceStore { Local = d };
        }
        catch (CryptographicException)
        {
            throw new InvalidDataException(AuthenticationError);
        }
        finally
        {
            CryptographicOperations.ZeroMemory(plain);
        }
    }

    /// <summary>
    /// Checks a file the person explicitly chose to read (key, attachment, backup to restore).
    /// Unlike <see cref="SafePath"/>, links are followed: dotfile managers, folders moved to another
    /// drive and cloud-synced folders commonly use them, and reading the chosen target is intended.
    /// Returns the resolved path, which callers use for every further access.
    /// Files the app writes or keeps in its own data directory still go through <see cref="SafePath"/>.
    /// </summary>
    public static string UserFile(string path)
    {
        if (path.Split(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar).Contains(".."))
            throw new IOException("Dateipfade mit .. sind nicht erlaubt.");
        var info = new FileInfo(Path.GetFullPath(path));
        if (info.LinkTarget is not null)
            info = info.ResolveLinkTarget(returnFinalTarget: true) as FileInfo
                ?? throw new IOException("Dateiverweis zeigt nicht auf eine Datei.");
        if (!info.Exists || info.Attributes.HasFlag(FileAttributes.Directory))
            throw new FileNotFoundException("Datei wurde nicht gefunden.");
        if (info.Attributes.HasFlag(FileAttributes.Device))
            throw new IOException("Gerätedateien sind hier nicht erlaubt.");
        return info.FullName;
    }

    public static void SafePath(string path)
    {
        if (path.Split(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar).Contains(".."))
            throw new IOException("Dateipfade mit .. sind nicht erlaubt.");
        var full = Path.GetFullPath(path);
        // macOS provides these root-owned compatibility aliases itself.
        if (OperatingSystem.IsMacOS())
        {
            if (full.StartsWith("/var/"))
                full = "/private" + full;
            else if (full.StartsWith("/tmp/"))
                full = "/private" + full;
        }
        for (var part = full; !string.IsNullOrEmpty(part); part = Path.GetDirectoryName(part))
        {
            var info = new FileInfo(part);
            if (
                info.LinkTarget is not null
                || (info.Exists && (info.Attributes & FileAttributes.ReparsePoint) != 0)
            )
                throw new IOException("Symbolische Dateiverweise sind hier nicht erlaubt.");
        }
        if (File.Exists(full) && new FileInfo(full).Attributes.HasFlag(FileAttributes.Device))
            throw new IOException("Gerätedateien sind hier nicht erlaubt.");
    }

    public static void Private(string path, bool directory = false)
    {
        if (!OperatingSystem.IsWindows())
            File.SetUnixFileMode(
                path,
                directory
                    ? UnixFileMode.UserRead | UnixFileMode.UserWrite | UnixFileMode.UserExecute
                    : UnixFileMode.UserRead | UnixFileMode.UserWrite
            );
    }

    public static void WriteAtomic(string path, byte[] bytes, bool previous = false)
    {
        path = Path.GetFullPath(path);
        SafePath(path);
        var dir = Path.GetDirectoryName(path)!;
        Directory.CreateDirectory(dir);
        var temp = Path.Combine(dir, ".itop-write-" + Guid.NewGuid().ToString("N"));
        try
        {
            using (
                var f = new FileStream(temp, FileMode.CreateNew, FileAccess.Write, FileShare.None)
            )
            {
                Private(temp);
                f.Write(bytes);
                f.Flush(true);
            }
            if (previous && File.Exists(path))
            {
                WriteAtomic(path + ".previous", File.ReadAllBytes(path));
            }
            File.Move(temp, path, true);
            Private(path);
        }
        finally
        {
            if (File.Exists(temp))
                File.Delete(temp);
        }
    }

    // Standalone server/key packages keep their own passphrase and independent random key.
    public static void Export(WorkspaceData d, string path, string password)
    {
        Validation.Password(password);
        var key = RandomNumberGenerator.GetBytes(32);
        try { Export(d, path, key, Protect(password, key), "package"); }
        finally { CryptographicOperations.ZeroMemory(key); }
    }

    internal static void Export(WorkspaceData d, string path, byte[] key, KeyProtection protection, string purpose)
    {
        Validation.Check(d);
        WriteAtomic(path, EncryptObject(d, key, protection, purpose));
        _ = Decrypt(Read(path), key);
    }
}
