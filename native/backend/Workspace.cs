using System.Security.Cryptography;

namespace Organizer;

public sealed partial class Workspace : IDisposable
{
    readonly object gate = new();
    readonly FileStream instance;
    byte[]? key;
    KeyProtection? protection;
    readonly PassphraseAttempts masterAttempts = new();
    WorkspaceData? data;
    WorkspaceStore? store;
    readonly SemaphoreSlim mutations = new(1);
    CancellationTokenSource workStop = new();
    long lastActivity = Environment.TickCount64;
    int generation;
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
                upgradeRequired = data is null && CryptoStore.LegacyHeader(FilePath),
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
            if (create) Validation.MasterPassword(password);
            var e = create ? null : CryptoStore.Read(FilePath);
            if (e?.Purpose is not (null or "vault"))
                throw new InvalidDataException("Diese Datei ist kein lokaler Arbeitsbereich.");
            var upgrade = e is not null && (e.Version == 1 || e.Iterations < CryptoStore.Iterations);
            if (upgrade && deviceKey is not null)
                throw new InvalidOperationException("Zum Aktualisieren des Bestands einmal mit der Master-Passphrase entsperren.");
            byte[]? k = null;
            try
            {
                WorkspaceStore next;
                if (e is null)
                {
                    next = new WorkspaceStore();
                    k = RandomNumberGenerator.GetBytes(32);
                }
                else if (deviceKey is not null)
                {
                    k = deviceKey.ToArray();
                    next = CryptoStore.DecryptStore(e, k);
                }
                else
                {
                    next = masterAttempts.Verify(() =>
                    {
                        k = CryptoStore.Derive(password, e);
                        return CryptoStore.DecryptStore(e, k);
                    });
                }
                next.MigrateBackupSettings();
                SealTeamFiles(next);
                KeyProtection slot;
                if (upgrade)
                {
                    var previousKey = k!;
                    k = RandomNumberGenerator.GetBytes(32);
                    try
                    {
                        slot = CryptoStore.Protect(password, k);
                        RotateFiles(next, previousKey, e!.Salt, k, slot, password, upgrading: true);
                    }
                    finally { CryptographicOperations.ZeroMemory(previousKey); }
                }
                else if (e is null)
                {
                    slot = CryptoStore.Protect(password, k!);
                    CryptoStore.WriteAtomic(FilePath, CryptoStore.EncryptStore(next, k!, slot));
                }
                else slot = new(e.Salt, e.Iterations, e.WrappedKey!);

                key = k;
                protection = slot;
                data = next.Local;
                store = next;
                selectedTeam = null;
                var oldStop = workStop;
                workStop = new CancellationTokenSource();
                oldStop.Dispose();
                catalogRevision++;
                generation++;
                lastActivity = Environment.TickCount64;
            }
            catch
            {
                if (k is not null) CryptographicOperations.ZeroMemory(k);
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
            protection = null;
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
        if (format3 && store?.NativeV3 != true && !File.Exists(FilePath + ".pre-v3"))
            CryptoStore.WriteAtomic(FilePath + ".pre-v3", File.ReadAllBytes(FilePath));
        next.NativeV3 = format3;
        var encrypted = CryptoStore.EncryptStore(next, key!, protection!);
        CryptoStore.WriteAtomic(FilePath, encrypted, true);
        var previous = store!;
        store = next;
        ClearObsoleteBackupFailures(next);
        if (selectedTeam is null) data = next.Local;
        CleanTeamFiles(next, previous);
    }

    public void Replace(WorkspaceData next, string password) => ReplaceStore(new WorkspaceStore { Local = next }, password);

    internal void ReplaceStore(WorkspaceStore next, string password, long? revision = null, int? expectedGeneration = null)
    {
        lock (backupWriter)
        lock (gate)
        {
            if (revision.HasValue && (catalogRevision != revision || generation != expectedGeneration))
                throw new InvalidOperationException("Der Zielbestand hat sich geändert. Wiederherstellung erneut prüfen.");
            Validation.MasterPassword(password);
            next.Check();
            next.MigrateBackupSettings();
            SealTeamFiles(next);
            var k = RandomNumberGenerator.GetBytes(32);
            try
            {
                var encrypted = CryptoStore.EncryptStore(next, k, CryptoStore.Protect(password, k));
                if (File.Exists(FilePath + ".pre-v2"))
                    File.Move(
                        FilePath + ".pre-v2",
                        FilePath + ".pre-v2.restore-" + Guid.NewGuid().ToString("N")
                    );
                if (File.Exists(FilePath + ".pre-v3"))
                    File.Move(FilePath + ".pre-v3", FilePath + ".pre-v3.restore-" + Guid.NewGuid().ToString("N"));
                ForgetDevice();
                File.Delete(RecentFile);
                CryptoStore.WriteAtomic(FilePath, encrypted, true);
                Lock();
            }
            finally
            {
                CryptographicOperations.ZeroMemory(k);
            }
        }
    }

    void VerifyMaster(string current)
    {
        masterAttempts.Verify(() =>
        {
            var check = CryptoStore.Unwrap(current, protection!);
            try
            {
                if (!CryptographicOperations.FixedTimeEquals(check, key!))
                    throw new InvalidDataException(CryptoStore.AuthenticationError);
                return true;
            }
            finally { CryptographicOperations.ZeroMemory(check); }
        });
    }

    public void ChangePassword(string current, string next)
    {
        // Serialize key rotation with the complete backup write, including verification.
        lock (backupWriter)
        lock (gate)
        {
            Require();
            Validation.MasterPassword(next);
            VerifyMaster(current);
            var k = RandomNumberGenerator.GetBytes(32);
            try
            {
                var slot = CryptoStore.Protect(next, k);
                RotateFiles(store!, key!, protection!.Salt, k, slot, next, upgrading: false);
                CryptographicOperations.ZeroMemory(key!);
                key = k;
                protection = slot;
                catalogRevision++;
            }
            catch
            {
                CryptographicOperations.ZeroMemory(k);
                throw;
            }
        }
    }

    void RotateFiles(WorkspaceStore current, byte[] oldKey, byte[] oldSalt, byte[] newKey, KeyProtection slot, string password, bool upgrading)
    {
        var encrypted = CryptoStore.EncryptStore(current, newKey, slot);
        WorkspaceStore Reopen(string path)
        {
            var envelope = CryptoStore.Read(path);
            if (envelope.Purpose is not (null or "vault"))
                throw new InvalidDataException("Ungültige Rückfallkopie.");
            // A previous attempt may already have committed a checkpoint before
            // the final atomic vault replacement. Reopen it with its own wrapper.
            WorkspaceStore checkpoint;
            if (envelope.Salt.SequenceEqual(oldSalt)) checkpoint = CryptoStore.DecryptStore(envelope, oldKey);
            else
            {
                var recoveryKey = CryptoStore.Derive(password, envelope);
                try { checkpoint = CryptoStore.DecryptStore(envelope, recoveryKey); }
                finally { CryptographicOperations.ZeroMemory(recoveryKey); }
            }
            checkpoint.MigrateBackupSettings();
            return checkpoint;
        }

        // Preserve the previous revision on a format upgrade. A password change
        // replaces it with a known-good copy of the current state as before.
        var previous = FilePath + ".previous";
        WorkspaceStore? recovery = current;
        if (upgrading && File.Exists(previous))
        {
            try { recovery = Reopen(previous); }
            catch (Exception ex) when (ex is InvalidDataException or System.Text.Json.JsonException)
            {
                // A restore may have left another workspace here under its own
                // master. Do not silently discard it or its recovery files.
                recovery = null;
            }
            if (recovery is not null) SealTeamFiles(recovery);
        }
        foreach (var suffix in new[] { ".pre-v2", ".pre-v3" })
        {
            var path = FilePath + suffix;
            if (File.Exists(path))
                CryptoStore.WriteAtomic(path, CryptoStore.EncryptStore(Reopen(path), newKey, slot));
            else if (suffix == ".pre-v2" && current.Local.MigratedFromV1)
                CryptoStore.WriteAtomic(path, encrypted);
        }
        if (File.Exists(RecentFile))
        {
            using var before = RecentCipher(oldKey, oldSalt);
            using var after = RecentCipher(newKey, slot.Salt);
            WriteVisits(after, ReadVisits(before));
        }
        ForgetDevice();
        if (recovery is not null)
            CryptoStore.WriteAtomic(previous, recovery == current ? encrypted : CryptoStore.EncryptStore(recovery, newKey, slot));
        CryptoStore.WriteAtomic(FilePath, encrypted);
        if (recovery is not null) CleanTeamFiles(current, recovery);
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
