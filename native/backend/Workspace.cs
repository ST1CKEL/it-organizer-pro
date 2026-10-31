using System.Security.Cryptography;

namespace Organizer;

public sealed class Workspace : IDisposable
{
    readonly object gate = new();
    readonly FileStream instance;
    byte[]? key;
    byte[]? salt;
    WorkspaceData? data;
    long lastActivity = Environment.TickCount64;
    int generation;
    bool needsUpgrade;
    long catalogRevision;
    public string DirectoryPath { get; }
    public string FilePath => Path.Combine(DirectoryPath, "workspace.itvault");
    public Action? Locked;

    public Workspace(string directory)
    {
        DirectoryPath = Path.GetFullPath(directory);
        CryptoStore.SafePath(DirectoryPath);
        Directory.CreateDirectory(DirectoryPath);
        CryptoStore.Private(DirectoryPath, true);
        var info = new DirectoryInfo(DirectoryPath);
        if (info.LinkTarget is not null)
            throw new IOException("Datenverzeichnis darf kein Dateiverweis sein.");
        CryptoStore.SafePath(Path.Combine(DirectoryPath, "instance.lock"));
        instance = new FileStream(
            Path.Combine(DirectoryPath, "instance.lock"),
            FileMode.OpenOrCreate,
            FileAccess.ReadWrite,
            FileShare.None
        );
        CryptoStore.Private(Path.Combine(DirectoryPath, "instance.lock"));
    }

    public int Generation
    {
        get
        {
            lock (gate)
                return generation;
        }
    }
    public bool Unlocked
    {
        get
        {
            lock (gate)
                return data is not null;
        }
    }

    public object Status()
    {
        lock (gate)
            return new
            {
                exists = File.Exists(FilePath),
                unlocked = data is not null,
                catalogRevision,
                idleMinutes = data?.Settings.IdleMinutes ?? 15,
                remainingSeconds = data is null
                    ? 0
                    : Math.Max(
                        0,
                        data.Settings.IdleMinutes * 60
                            - (Environment.TickCount64 - lastActivity) / 1000
                    ),
                version = Updates.Current,
                architecture = "C# / Rust",
                directory = DirectoryPath,
            };
    }

    public void Unlock(string password, bool create)
    {
        lock (gate)
        {
            if (data is not null)
                throw new InvalidOperationException("Arbeitsbereich ist bereits entsperrt.");
            if (create && File.Exists(FilePath))
                throw new InvalidOperationException("Arbeitsbereich existiert bereits.");
            Envelope? e = null;
            if (create)
                Validation.Password(password);
            else
                e = CryptoStore.Read(FilePath);
            var s = e?.Salt ?? RandomNumberGenerator.GetBytes(32);
            var k = CryptoStore.Derive(password, s);
            try
            {
                var d = e is null ? new WorkspaceData() : CryptoStore.Decrypt(e, k);
                if (create)
                    CryptoStore.WriteAtomic(FilePath, CryptoStore.Encrypt(d, k, s));
                key = k;
                salt = s;
                data = d;
                needsUpgrade = d.MigratedFromV1;
                catalogRevision++;
                generation++;
                lastActivity = Environment.TickCount64;
            }
            catch
            {
                CryptographicOperations.ZeroMemory(k);
                throw;
            }
        }
    }

    public void Activity()
    {
        lock (gate)
        {
            Require();
            lastActivity = Environment.TickCount64;
        }
    }

    public void Tick()
    {
        lock (gate)
        {
            if (
                data is not null
                && Environment.TickCount64 - lastActivity >= data.Settings.IdleMinutes * 60000
            )
                Lock();
        }
    }

    public void Lock()
    {
        lock (gate)
        {
            generation++;
            if (key is not null)
                CryptographicOperations.ZeroMemory(key);
            key = null;
            salt = null;
            data = null;
            Locked?.Invoke();
        }
    }

    void Require()
    {
        if (data is null || key is null)
            throw new InvalidOperationException("APP_LOCKED");
    }

    public T Read<T>(Func<WorkspaceData, T> action)
    {
        lock (gate)
        {
            Require();
            return action(data!);
        }
    }

    public WorkspaceData Clone() => Read(Json.Clone);

    public T Change<T>(Func<WorkspaceData, T> action)
    {
        lock (gate)
        {
            Require();
            // Keep the original encrypted v1 file beyond the rolling .previous copy.
            if (needsUpgrade)
            {
                // JSON format upgrade is additive; preserve a ciphertext checkpoint once.
                CryptoStore.WriteAtomic(FilePath + ".pre-v2", File.ReadAllBytes(FilePath));
            }
            var draft = Json.Clone(data!);
            var result = action(draft);
            Validation.Check(draft);
            CryptoStore.WriteAtomic(FilePath, CryptoStore.Encrypt(draft, key!, salt!), true);
            data = draft;
            needsUpgrade = false;
            catalogRevision++;
            return result;
        }
    }

    public void Replace(WorkspaceData next, string password)
    {
        lock (gate)
        {
            Validation.Password(password);
            Validation.Check(next);
            var s = RandomNumberGenerator.GetBytes(32);
            var k = CryptoStore.Derive(password, s);
            try
            {
                if (File.Exists(FilePath + ".pre-v2"))
                    File.Move(
                        FilePath + ".pre-v2",
                        FilePath + ".pre-v2.restore-" + Guid.NewGuid().ToString("N")
                    );
                CryptoStore.WriteAtomic(FilePath, CryptoStore.Encrypt(next, k, s), true);
                Lock();
            }
            finally
            {
                CryptographicOperations.ZeroMemory(k);
            }
        }
    }

    public void ChangePassword(string current, string next)
    {
        lock (gate)
        {
            Require();
            Validation.Password(next);
            var old = CryptoStore.Derive(current, salt!);
            try
            {
                if (!CryptographicOperations.FixedTimeEquals(old, key!))
                    throw new InvalidDataException("Bisherige Passphrase stimmt nicht.");
            }
            finally
            {
                CryptographicOperations.ZeroMemory(old);
            }
            var s = RandomNumberGenerator.GetBytes(32);
            var k = CryptoStore.Derive(next, s);
            try
            {
                if (needsUpgrade)
                    CryptoStore.WriteAtomic(FilePath + ".pre-v2", File.ReadAllBytes(FilePath));
                var encrypted = CryptoStore.Encrypt(data!, k, s);
                if (File.Exists(FilePath + ".pre-v2"))
                {
                    var checkpoint = CryptoStore.Decrypt(
                        CryptoStore.Read(FilePath + ".pre-v2"),
                        key!
                    );
                    CryptoStore.WriteAtomic(
                        FilePath + ".pre-v2",
                        CryptoStore.Encrypt(checkpoint, k, s)
                    );
                }
                // The local recovery copy must not keep accepting the former master passphrase.
                CryptoStore.WriteAtomic(FilePath + ".previous", encrypted);
                CryptoStore.WriteAtomic(FilePath, encrypted);
            }
            catch
            {
                CryptographicOperations.ZeroMemory(k);
                throw;
            }
            CryptographicOperations.ZeroMemory(key!);
            key = k;
            salt = s;
            needsUpgrade = false;
        }
    }

    public void Audit(
        string server,
        string client,
        string action,
        string result,
        string command = ""
    ) =>
        Change(d =>
        {
            d.Audit.Insert(
                0,
                new(
                    DateTimeOffset.UtcNow.ToUnixTimeSeconds(),
                    server,
                    client,
                    action,
                    result,
                    command.Length == 0
                        ? ""
                        : Convert.ToHexString(
                            SHA256.HashData(System.Text.Encoding.UTF8.GetBytes(command))
                        )
                )
            );
            if (d.Audit.Count > 20000)
                d.Audit.RemoveRange(20000, d.Audit.Count - 20000);
            return true;
        });

    public object Snapshot() =>
        Read(d => new
        {
            servers = d.Servers,
            keys = d.Keys,
            templates = d.Templates,
            credentials = d.Credentials.Select(c => new
            {
                c.Id,
                c.Name,
                c.Kind,
                c.ServerId,
                c.RepositoryId,
                c.Username,
                c.Url,
            }),
            privateKeyIds = d.PrivateKeys.Keys,
            hostPins = d.HostPins,
            audit = d.Audit.Select(a => new
            {
                a.Time,
                at = DateTimeOffset
                    .FromUnixTimeSeconds(a.Time)
                    .ToLocalTime()
                    .ToString("dd.MM.yyyy HH:mm"),
                a.ServerId,
                a.Client,
                a.Action,
                a.Result,
                a.CommandHash,
            }),
            settings = new
            {
                d.Settings.IdleMinutes,
                d.Settings.BackupDirectory,
                d.Settings.BackupHours,
                d.Settings.BackupRetention,
                d.Settings.LastBackup,
                d.Settings.LastBackupPath,
            },
        });

    public void Dispose()
    {
        Lock();
        instance.Dispose();
    }
}
