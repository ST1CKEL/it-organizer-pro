using System.Formats.Tar;
using System.IO.Compression;
using System.Runtime.InteropServices;
using System.Runtime.Versioning;
using System.Security.Cryptography;
using System.Text.Json;
using Microsoft.Win32.SafeHandles;

namespace Organizer;

[SupportedOSPlatform("linux")]
internal sealed class LinuxUpdatePackage : IDisposable
{
    internal static readonly string[] Members =
    [
        "IT-Organizer-Pro", "Organizer.Backend", "itop-key-export", "itop-legacy-import", "itop-team-crypto",
        "install-launcher.sh", "icon.png", "LIESMICH.md", "MANUAL-ACCEPTANCE.md", "VALIDATION.md", "TESTLAB.md",
        "DESIGN-2026.md", "TEAM-ARCHITECTURE-2026.md", "licenses/RedHatText-LICENSE", "licenses/SourceCodePro-LICENSE.md",
        "licenses/UnicodeFallback-OFL.txt", "licenses/NotoEmoji-OFL.txt", "licenses/THIRD-PARTY-NOTICES.txt", "BUILD-INFO.json"
    ];
    const string StageName = ".itop-linux-update";
    const string OwnerMark = "it-organizer-linux-update-v1";
    const UnixFileMode PrivateDirectory = UnixFileMode.UserRead | UnixFileMode.UserWrite | UnixFileMode.UserExecute;
    readonly string root, stage;
    readonly SafeFileHandle directoryLock;
    readonly Dictionary<string, byte[]> digests = [];
    bool keepBackup, createdStage;
    internal bool RollbackComplete { get; private set; }

    [StructLayout(LayoutKind.Explicit, Size = 256)]
    struct Statx
    {
        [FieldOffset(20)] public uint User;
        [FieldOffset(28)] public ushort Mode;
    }

    [DllImport("libc", SetLastError = true)]
    static extern int statx(int dir, string path, int flags, uint mask, out Statx stat);
    [DllImport("libc")] static extern uint geteuid();
    [DllImport("libc")] static extern uint getuid();
    [DllImport("libc", SetLastError = true)] static extern SafeFileHandle open(string path, int flags);
    [DllImport("libc", SetLastError = true)] static extern int flock(SafeFileHandle fd, int operation);
    [DllImport("libc", SetLastError = true)] static extern int fsync(SafeFileHandle fd);

    internal static uint User
    {
        get
        {
            var uid = getuid();
            if (uid == 0 || geteuid() != uid)
                throw new InvalidOperationException("Bitte das Update mit dem normalen Benutzerkonto ohne sudo starten.");
            return uid;
        }
    }

    static Statx? Inspect(string path)
    {
        if (statx(-100, path, 0x100, 0xB, out var st) == 0) return st; // no-follow, type/mode/UID
        if (Marshal.GetLastPInvokeError() == 2) return null;
        throw new IOException("Dateipfad konnte nicht geprüft werden: " + path);
    }

    internal static void CheckDirectory(string path)
    {
        var uid = User;
        // A user namespace can map the filesystem root owner to its overflow UID.
        var systemOwner = Inspect("/")!.Value.User;
        if (!Path.IsPathFullyQualified(path) || path != Path.GetFullPath(path)) throw new IOException("Ungültiger Installationspfad.");
        for (string? dir = path; dir != null; dir = Path.GetDirectoryName(dir))
        {
            var st = Inspect(dir) ?? throw new DirectoryNotFoundException(dir);
            if ((st.Mode & 0xF000) != 0x4000 || (st.User != uid && (dir == path || st.User != systemOwner))
                || ((st.Mode & 0x12) != 0 && (dir == path || (st.Mode & 0x200) == 0)))
                throw new IOException("Die Installation benötigt ein eigenes, geschütztes Benutzerverzeichnis: " + dir);
        }
    }

    static bool RegularFile(string path)
    {
        var st = Inspect(path);
        if (!st.HasValue) return false;
        if ((st.Value.Mode & 0xF000) != 0x8000 || st.Value.User != User || (st.Value.Mode & 0xC12) != 0)
            throw new IOException("Unzulässige Paketdatei: " + path);
        return true;
    }

    static SafeFileHandle OpenDirectory(string path)
    {
        var handle = open(path, 0x90000 | 0x20000); // O_DIRECTORY | O_CLOEXEC | O_NOFOLLOW
        if (handle.IsInvalid) throw new IOException("Programmverzeichnis konnte nicht geöffnet werden: " + path);
        return handle;
    }

    static void SyncDirectory(string path)
    {
        using var dir = OpenDirectory(path);
        if (fsync(dir) != 0) throw new IOException("Paketverzeichnis konnte nicht synchronisiert werden: " + path);
    }

    internal LinuxUpdatePackage(string frontend)
    {
        root = Path.GetDirectoryName(frontend)!;
        CheckDirectory(root);
        stage = Path.Combine(root, StageName);
        directoryLock = OpenDirectory(root);
        try
        {
            if (flock(directoryLock, 6) != 0) throw new IOException("In diesem Programmordner läuft bereits ein Update.");
            if (Inspect(stage) is not null) Recover();
        }
        catch { directoryLock.Dispose(); throw; }
    }

    internal static void RecoverIfNeeded(string frontend)
    {
        if (Inspect(Path.Combine(Path.GetDirectoryName(frontend)!, StageName)) is not null)
        {
            using var transaction = new LinuxUpdatePackage(frontend);
        }
    }

    string Slot(string prefix, int index) => Path.Combine(stage, prefix + index);
    string Target(int index) => Path.Combine(root, Members[index]);

    void CheckTargets()
    {
        CheckDirectory(root);
        CheckDirectory(Path.Combine(root, "licenses"));
        foreach (var member in Members) RegularFile(Path.Combine(root, member));
    }

    static void CopyDurable(string source, string destination)
    {
        using var input = File.OpenRead(source);
        using var output = new FileStream(destination, FileMode.CreateNew, FileAccess.Write, FileShare.None);
        input.CopyTo(output);
        File.SetUnixFileMode(destination, File.GetUnixFileMode(source));
        output.Flush(true);
    }

    void Mark(string name, string content)
    {
        using var marker = new FileStream(Path.Combine(stage, name), FileMode.CreateNew, FileAccess.Write, FileShare.None);
        marker.Write(System.Text.Encoding.UTF8.GetBytes(content));
        marker.Flush(true);
        SyncDirectory(stage);
    }

    // Before exchanging the first file, all old file contents and modes are durable.
    // Backups are retained during recovery, so interrupted restoration itself is repeatable.
    void Restore()
    {
        CheckTargets();
        for (int i = 0; i < Members.Length; i++)
        {
            var previous = Slot("old-", i);
            var restore = Slot("restore-", i);
            if (RegularFile(restore)) File.Delete(restore);
            if (RegularFile(previous))
            {
                CopyDurable(previous, restore);
                File.Move(restore, Target(i), true);
            }
            else File.Delete(Target(i));
        }
        SyncDirectory(Path.Combine(root, "licenses"));
        SyncDirectory(root);
        File.Delete(Path.Combine(stage, "pending"));
        SyncDirectory(stage);
        RollbackComplete = true;
    }

    void Recover()
    {
        CheckDirectory(stage);
        var owner = Path.Combine(stage, "owner");
        if (!RegularFile(owner) || new FileInfo(owner).Length != OwnerMark.Length || File.ReadAllText(owner) != OwnerMark)
            throw new IOException("Der Arbeitsordner des Updaters ist bereits anderweitig belegt: " + stage);
        var allowed = new HashSet<string>(StringComparer.Ordinal) { "pending", "owner" };
        for (int i = 0; i < Members.Length; i++)
            foreach (var prefix in new[] { "new-", "old-", "restore-" }) allowed.Add(prefix + i);
        foreach (var path in Directory.EnumerateFileSystemEntries(stage))
            if (!allowed.Contains(Path.GetFileName(path)) || !RegularFile(path)) throw new IOException("Unbekannte Datei im Update-Arbeitsordner.");
        if (RegularFile(Path.Combine(stage, "pending"))) Restore();
        Directory.Delete(stage, true);
        SyncDirectory(root);
    }

    public void Stage(byte[] bytes, string version)
    {
        CheckTargets();
        Directory.CreateDirectory(stage, PrivateDirectory);
        createdStage = true;
        Mark("owner", OwnerMark);
        using var packed = new GZipStream(new MemoryStream(bytes, false), CompressionMode.Decompress);
        using var tar = new TarReader(packed);
        var seen = new HashSet<string>(StringComparer.Ordinal);
        long total = 0;
        const string prefix = "IT-Organizer-Pro/";
        while (tar.GetNextEntry() is { } entry)
        {
            var name = entry.Name;
            if (!seen.Add(name)) throw new InvalidDataException("Doppelter TAR-Eintrag.");
            if (entry.EntryType == TarEntryType.Directory && name.TrimEnd('/') is "IT-Organizer-Pro" or "IT-Organizer-Pro/licenses") continue;
            if (!name.StartsWith(prefix, StringComparison.Ordinal) || entry.EntryType is not (TarEntryType.RegularFile or TarEntryType.V7RegularFile))
                throw new InvalidDataException("Ungültiger TAR-Eintrag.");
            var member = name[prefix.Length..];
            int i = Array.IndexOf(Members, member);
            if (i < 0 || entry.Length is <= 0 or > 536870912 || (total += entry.Length) > 1073741824 || entry.DataStream == null)
                throw new InvalidDataException("Unerwartete TAR-Datei oder Paketgröße.");
            var staged = Slot("new-", i);
            using var output = new FileStream(staged, FileMode.CreateNew, FileAccess.ReadWrite, FileShare.None);
            entry.DataStream.CopyTo(output);
            if (output.Length != entry.Length) throw new InvalidDataException("Unvollständige TAR-Datei.");
            File.SetUnixFileMode(staged, i < 6 ? (UnixFileMode)0x1ED : (UnixFileMode)0x1A4);
            output.Flush(true);
            output.Position = 0;
            digests.Add(member, SHA256.HashData(output));
        }
        if (digests.Count != Members.Length) throw new InvalidDataException("Das Linux-Paket ist unvollständig.");
        CheckMetadata(Slot("new-", Members.Length - 1), version);
    }

    internal static void CheckMetadata(string file, string version)
    {
        if (!RegularFile(file) || new FileInfo(file).Length > 16384) throw new InvalidDataException("Paketinformationen fehlen.");
        using var info = JsonDocument.Parse(File.ReadAllBytes(file));
        if (Api.S(info.RootElement, "platform") != "linux-x64" || Api.S(info.RootElement, "version") != version)
            throw new InvalidDataException("Linux-Paket oder installierte Version passt nicht zum Update.");
    }

    public void Apply(Action startNew)
    {
        CheckTargets();
        for (int i = 0; i < Members.Length; i++)
            if (RegularFile(Target(i))) CopyDurable(Target(i), Slot("old-", i));
        Mark("pending", "");
        SyncDirectory(root);
        try
        {
            for (int i = 0; i < Members.Length; i++)
            {
                var staged = Slot("new-", i);
                if (!RegularFile(staged)) throw new IOException("Vorbereitete Datei fehlt.");
                using var input = File.OpenRead(staged);
                if (!SHA256.HashData(input).SequenceEqual(digests[Members[i]]))
                    throw new InvalidDataException("Eine vorbereitete Datei wurde nach der Prüfung verändert.");
                File.Move(staged, Target(i), true);
            }
            SyncDirectory(Path.Combine(root, "licenses"));
            SyncDirectory(root);
            startNew();
            File.Delete(Path.Combine(stage, "pending"));
            SyncDirectory(stage);
        }
        catch (Exception failure)
        {
            try { Restore(); }
            catch (Exception recovery)
            {
                keepBackup = true;
                throw new IOException($"Wiederherstellung unvollständig. Sicherung: {stage}. {failure.Message} {recovery.Message}", failure);
            }
            throw;
        }
    }

    public void Dispose()
    {
        try
        {
            if (createdStage && !keepBackup && Directory.Exists(stage)) Directory.Delete(stage, true);
        }
        finally { directoryLock.Dispose(); }
    }
}
