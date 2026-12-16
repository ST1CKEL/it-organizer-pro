using System.Security.Cryptography;

namespace Organizer;

public sealed partial class Workspace : IDisposable
{
    readonly object gate = new();
    readonly FileStream instance;
    byte[]? key;
    byte[]? salt;
    // PBKDF2 iterations the current key was derived with (see CryptoStore.Iterations).
    int iterations;
    WorkspaceData? data;
    WorkspaceStore? store;
    readonly SemaphoreSlim mutations = new(1);
    CancellationTokenSource workStop = new();
    long lastActivity = Environment.TickCount64;
    int generation;
    bool needsUpgrade;
    long catalogRevision;
    public long CatalogRevision { get { lock (gate) return catalogRevision; } }
    public string DirectoryPath { get; }
    public string FilePath => Path.Combine(DirectoryPath, "workspace.itvault");
    public Action? Locked;
    public Action? ContextChanged;

    internal RdpSessions Rdp { get; }
    public Workspace(string directory) : this(directory, null) { }
    internal Workspace(string directory, Func<System.Diagnostics.ProcessStartInfo>? rdpWorker)
    {
        Rdp = new RdpSessions(this, rdpWorker);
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
                deviceUnlock = new { enabled = File.Exists(DeviceFile), available = PlatformKeys.Available, name = PlatformKeys.Name },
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
                context = data is null ? null : Context(),
            };
    }

    public void Unlock(string password, bool create) => UnlockCore(password, create, null);

    void UnlockCore(string password, bool create, byte[]? deviceKey)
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
            var k = deviceKey?.ToArray() ?? (e is null ? CryptoStore.Derive(password, s) : CryptoStore.Derive(password, e));
            try
            {
                var next = e is null ? new WorkspaceStore() : CryptoStore.DecryptStore(e, k);
                next.MigrateBackupSettings();
                var d = next.Local;
                if (create)
                    CryptoStore.WriteAtomic(FilePath, CryptoStore.Encrypt(d, k, s));
                key = k;
                salt = s;
                iterations = e?.Iterations ?? CryptoStore.Iterations;
                data = d;
                store = next;
                selectedTeam = null;
                var oldStop = workStop;
                workStop = new CancellationTokenSource();
                oldStop.Dispose();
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
            // Strengthen an older key derivation now that the passphrase is at hand. A v1 vault first
            // gets its .pre-v2 checkpoint on the next save; its derivation is upgraded on a later unlock.
            if (deviceKey == null && iterations < CryptoStore.Iterations && !needsUpgrade)
            {
                try { Rekey(password); }
                catch (Exception failure) when (failure is IOException or UnauthorizedAccessException)
                {
                    // Keep working with the existing key; the next unlock tries again.
                }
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
        // Network/crypto work never holds gate. Cancel it before waiting for local persistence.
        workStop.Cancel();
        lock (gate)
        {
            workStop.Cancel();
            Rdp.StopAll();
            generation++;
            if (key is not null)
                CryptographicOperations.ZeroMemory(key);
            key = null;
            salt = null;
            data = null;
            store = null;
            selectedTeam = null;
            backupFailures.Clear();
            editBases.Clear();
            comparisonSession = null;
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

    public T Change<T>(Func<WorkspaceData, T> action) => ChangeCore(action);

    void SaveStore(WorkspaceStore next)
    {
        Require();
        next.Check();
        var format3 = store?.NativeV3 == true || next.Teams.Count > 0;
        if (needsUpgrade) CryptoStore.WriteAtomic(FilePath + ".pre-v2", File.ReadAllBytes(FilePath));
        if (format3 && store?.NativeV3 != true && !File.Exists(FilePath + ".pre-v3"))
            CryptoStore.WriteAtomic(FilePath + ".pre-v3", File.ReadAllBytes(FilePath));
        var encrypted = format3
            ? CryptoStore.EncryptStore(next, key!, salt!, iterations)
            : CryptoStore.Encrypt(next.Local, key!, salt!, iterations);
        CryptoStore.WriteAtomic(FilePath, encrypted, true);
        next.NativeV3 = format3;
        var previous = store!;
        store = next;
        ClearObsoleteBackupFailures(next);
        if (selectedTeam is null) data = next.Local;
        needsUpgrade = false;
        CleanTeamFiles(next, previous);
    }

    public void Replace(WorkspaceData next, string password) => ReplaceStore(new WorkspaceStore { Local = next }, password);

    internal void ReplaceStore(WorkspaceStore next, string password, long? revision = null, int? expectedGeneration = null)
    {
        lock (gate)
        {
            if (revision.HasValue && (catalogRevision != revision || generation != expectedGeneration))
                throw new InvalidOperationException("Der Zielbestand hat sich geändert. Wiederherstellung erneut prüfen.");
            Validation.Password(password);
            next.Check();
            var s = RandomNumberGenerator.GetBytes(32);
            var k = CryptoStore.Derive(password, s);
            try
            {
                var encrypted = next.NativeV3 || next.Teams.Count != 0
                    ? CryptoStore.EncryptStore(next, k, s) : CryptoStore.Encrypt(next.Local, k, s);
                if (File.Exists(FilePath + ".pre-v2"))
                    File.Move(
                        FilePath + ".pre-v2",
                        FilePath + ".pre-v2.restore-" + Guid.NewGuid().ToString("N")
                    );
                if (File.Exists(FilePath + ".pre-v3"))
                    File.Move(FilePath + ".pre-v3", FilePath + ".pre-v3.restore-" + Guid.NewGuid().ToString("N"));
                ForgetDevice();
                CryptoStore.WriteAtomic(FilePath, encrypted, true);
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
            var old = CryptoStore.Derive(current, salt!, iterations);
            try
            {
                if (!CryptographicOperations.FixedTimeEquals(old, key!))
                    throw new InvalidDataException("Bisherige Passphrase stimmt nicht.");
            }
            finally
            {
                CryptographicOperations.ZeroMemory(old);
            }
            Rekey(next);
        }
    }

    /// <summary>
    /// Re-encrypts the vault, its .previous copy and any format checkpoints under a fresh salt with
    /// the current key derivation. Used for a passphrase change and to upgrade the derivation.
    /// </summary>
    void Rekey(string next)
    {
        lock (gate)
        {
            Require();
            var s = RandomNumberGenerator.GetBytes(32);
            var k = CryptoStore.Derive(next, s);
            try
            {
                if (needsUpgrade)
                    CryptoStore.WriteAtomic(FilePath + ".pre-v2", File.ReadAllBytes(FilePath));
                var encrypted = store!.NativeV3 ? CryptoStore.EncryptStore(store, k, s) : CryptoStore.Encrypt(store.Local, k, s);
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
                if (File.Exists(FilePath + ".pre-v3"))
                {
                    var checkpoint = CryptoStore.DecryptStore(CryptoStore.Read(FilePath + ".pre-v3"), key!);
                    CryptoStore.WriteAtomic(FilePath + ".pre-v3", checkpoint.NativeV3
                        ? CryptoStore.EncryptStore(checkpoint, k, s) : CryptoStore.Encrypt(checkpoint.Local, k, s));
                }
                ForgetDevice();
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
            iterations = CryptoStore.Iterations;
            needsUpgrade = false;
            catalogRevision++;
        }
    }

    public void Audit(
        string server,
        string client,
        string action,
        string result,
        string command = "",
        int? generation = null
    ) =>
        Change(d =>
        {
            if (generation is not null && generation != this.generation)
                throw new InvalidOperationException("Der Arbeitsbereich wurde gewechselt.");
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

    TabLabel[] VisibleTabLabels(WorkspaceData d)
    {
        if (d.Settings.TabLabels is not { } labels || selectedTeam != null && Profile(selectedTeam.Profile).Revoked)
            return [];
        var visible = d.Servers.Where(s => !s.Archived).Select(s => s.Id).ToHashSet();
        return labels.Where(l => visible.Contains(l.Id)).ToArray();
    }

    internal object SaveTabLabel(string contextId, TabLabel label)
    {
        lock (gate)
        {
            DemandReadableTeam();
            if (contextId != (selectedTeam?.Profile.ToString("N") ?? "local"))
                throw new InvalidOperationException("Arbeitsbereich gewechselt. Tab erneut auswählen.");
            label.Check();
            label = label with { Alias = label.Alias.Trim(), Group = label.Group.Trim() };
            if (!data!.Servers.Any(s => s.Id == label.Id && !s.Archived))
                throw new InvalidDataException("Der Server ist nicht gespeichert oder wurde archiviert.");

            // A private preference never requires a team editing lease or a network write.
            var draft = Json.Clone(data);
            var labels = draft.Settings.TabLabels ??= [];
            labels.RemoveAll(l => l.Id == label.Id && l.Protocol == label.Protocol && l.Slot == label.Slot);
            if (label.Alias.Length > 0 || label.Group.Length > 0) labels.Add(label);
            SavePersonal(draft);
            return new { tabLabels = VisibleTabLabels(draft), tabLabelsRevision = catalogRevision };
        }
    }

    public object Snapshot() =>
        Read(d => new
        {
            rdpAvailable = Rdp.Available,
            recent = Visits(),
            tabLabels = VisibleTabLabels(d),
            tabLabelsRevision = catalogRevision,
            context = Context(),
            servers = d.Servers,
            keys = d.Keys,
            templates = d.Templates,
            credentialHealth = VaultSecurity.Health(d),
            credentials = d.Credentials.Select(c => new
            {
                c.Id,
                c.Name,
                c.Kind,
                c.ServerId,
                c.ServerIds,
                c.ExpiresOn,
                c.ReminderDays,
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
                lastBackupAt = BackupDate(d.Settings.LastBackup),
                nextBackupAt = d.Settings.LastAutomaticBackup > 0
                    ? BackupDate(d.Settings.LastAutomaticBackup + d.Settings.BackupHours * 3600L) : "",
            },
        });

    public void Dispose()
    {
        Lock();
        instance.Dispose();
    }
}
