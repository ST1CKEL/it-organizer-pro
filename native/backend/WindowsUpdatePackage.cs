using System.Diagnostics;
using System.IO.Compression;
using System.Security.Cryptography;
using System.Text.Json;

namespace Organizer;

// Only package-owned files are exchanged. An installed workspace, user-added files,
// ACLs and shortcuts stay at their existing paths, including in portable installations.
internal sealed class WindowsUpdatePackage : IDisposable
{
    const string Programs = "IT-Organizer-Pro/";
    static readonly string[] Members =
    [
        "LICENSE", "LIESMICH.md", "licenses/LICENSE", "licenses/NotoEmoji-OFL.txt",
        "licenses/SourceCodePro-LICENSE.md", "licenses/THIRD-PARTY-NOTICES.txt", "licenses/UnicodeFallback-OFL.txt",
        "BUILD-INFO.json", "build-status.json", Programs + "itop-key-export.exe", Programs + "itop-legacy-import.exe",
        Programs + "itop-team-crypto.exe", Programs + "Organizer.Backend.exe", Programs + WindowsUpdateInstaller.Frontend,
    ];
    const string RdpReport = "RDP-BUILD.json";
    const string RdpNotices = "RDP-NOTICES.txt";
    static readonly string[] RdpBinaries =
    [
        "itop-rdp.exe", "libfreerdp3.dll", "libfreerdp-client3.dll", "libwinpr3.dll",
        "libcrypto-3-x64.dll", "libssl-3-x64.dll", "libwinpthread-1.dll",
    ];
    static readonly string[] RdpMembers =
    [
        RdpReport, Programs + RdpNotices, .. RdpBinaries.Select(name => Programs + name),
    ];
    static readonly JsonDocumentOptions StrictJson = new() { AllowDuplicateProperties = false };
    readonly string programDir, docsDir, stage;
    readonly FileStream installLock;
    readonly List<(string Source, string Destination, string Backup, byte[] Hash)> files = [];
    bool keepBackup;
    bool ready;
    public bool RollbackComplete { get; private set; }

    internal WindowsUpdatePackage(string frontend, string installedVersion)
    {
        programDir = Path.GetDirectoryName(Path.GetFullPath(frontend))!;
        CryptoStore.SafePath(programDir);
        // ZIP distributions keep metadata beside the program subdirectory. A client
        // copied out of its original package gets a private metadata directory instead.
        var parent = Directory.GetParent(programDir)?.FullName;
        docsDir = parent != null && Path.GetFileName(programDir).Equals("IT-Organizer-Pro", StringComparison.OrdinalIgnoreCase)
            && HasMetadata(parent, installedVersion) ? parent : Path.Combine(programDir, ".itop-release-info");
        if (docsDir != parent && Directory.Exists(docsDir) && !HasMetadata(docsDir, installedVersion))
            throw new IOException("Der Zielordner für die Paketinformationen ist bereits anderweitig belegt.");
        var lockPath = Path.Combine(programDir, ".itop-update.lock");
        CryptoStore.SafePath(lockPath);
        installLock = new FileStream(lockPath, FileMode.CreateNew, FileAccess.ReadWrite, FileShare.None, 4096,
            FileOptions.DeleteOnClose);
        stage = Path.Combine(programDir, ".itop-update-" + Guid.NewGuid().ToString("N"));
        try { Directory.CreateDirectory(stage); }
        catch { installLock.Dispose(); throw; }
    }

    static bool HasMetadata(string dir, string version)
    {
        var path = Path.Combine(dir, "build-status.json");
        CryptoStore.SafePath(path);
        if (!File.Exists(path) || new FileInfo(path).Length > 16384) return false;
        try
        {
            using var json = JsonDocument.Parse(File.ReadAllBytes(path));
            return json.RootElement.ValueKind == JsonValueKind.Object && Api.S(json.RootElement, "platform") == "windows-x64"
                && Api.S(json.RootElement, "version") == version;
        }
        catch (JsonException) { return false; }
    }

    static Dictionary<string, string> ReadRdpHashes(string path)
    {
        using var report = JsonDocument.Parse(File.ReadAllBytes(path), StrictJson);
        var root = report.RootElement;
        if (root.ValueKind != JsonValueKind.Object || Api.S(root, "platform") != "windows-x64"
            || !root.TryGetProperty("problems", out var problems)
            || problems.ValueKind != JsonValueKind.Array || problems.GetArrayLength() != 0
            || !root.TryGetProperty("files", out var files) || files.ValueKind != JsonValueKind.Object
            || !RdpBinaries.ToHashSet(StringComparer.Ordinal).SetEquals(files.EnumerateObject().Select(p => p.Name)))
            throw new InvalidDataException("Der RDP-Prüfbericht ist unvollständig oder meldet Fehler.");
        var hashes = new Dictionary<string, string>(StringComparer.Ordinal)
        {
            [Programs + RdpNotices] = Api.S(root, "noticesSha256"),
        };
        foreach (var name in RdpBinaries)
        {
            var file = files.GetProperty(name);
            if (file.ValueKind != JsonValueKind.Object)
                throw new InvalidDataException($"Ungültiger RDP-Prüfbericht für {name}.");
            hashes.Add(Programs + name, Api.S(file, "sha256"));
        }
        return hashes;
    }

    void CheckRdpDestination(bool withRdp, bool transition)
    {
        // Never silently leave an old RDP worker or a DLL from a preview in an upgraded app.
        foreach (var name in new[] { "liburiparser-1.dll", "libgcc_s_seh-1.dll", "zlib1.dll" })
            if (Path.Exists(Path.Combine(programDir, name)))
                throw new IOException($"Veraltete RDP-Bibliothek im Programmordner ({name}). Bitte die neue Version in einem leeren Ordner installieren.");
        if (withRdp && !transition) return;
        foreach (var member in RdpMembers)
        {
            var path = Destination(member);
            CryptoStore.SafePath(path);
            if (Path.Exists(path))
                throw new InvalidDataException(transition
                    ? $"Die neue Paketdatei {member} ist bereits belegt. Bitte die neue Version in einem leeren Ordner installieren."
                    : "Die Installation enthält RDP-Dateien. Bitte eine vollständige Ausgabe mit RDP verwenden.");
        }
    }

    string Destination(string member) => member.StartsWith(Programs, StringComparison.Ordinal)
        ? Path.Combine(programDir, member[Programs.Length..]) : Path.Combine(docsDir, member);

    public void Stage(byte[] zip, string version, string? transitionInstaller = null)
    {
        if (files.Count != 0) throw new InvalidOperationException("Das Update wurde bereits vorbereitet.");
        using var archive = new ZipArchive(new MemoryStream(zip, false), ZipArchiveMode.Read);
        const string prefix = "windows-x64/";
        bool withRdp = archive.GetEntry(prefix + RdpReport) != null;
        if (transitionInstaller != null && !withRdp)
            throw new InvalidDataException("Für dieses Update wird das Windows-Paket mit RDP benötigt.");
        string[] members = withRdp ? [.. Members, .. RdpMembers] : Members;
        // Exact comparison rejects duplicate names, ADS, symlinks, traversal and Win32
        // aliases. No filename supplied by the ZIP is used to construct a target path.
        if (archive.Entries.Count != members.Length
            || !members.Select(m => prefix + m).ToHashSet(StringComparer.Ordinal)
                .SetEquals(archive.Entries.Select(e => e.FullName)))
            throw new InvalidDataException("Das Update enthält unerwartete oder fehlende Paketdateien.");
        CheckRdpDestination(withRdp, transitionInstaller != null);
        Dictionary<string, string>? rdpHashes = null;
        long total = 0;
        foreach (var member in members)
        {
            var entry = archive.GetEntry(prefix + member)!;
            int unixType = (entry.ExternalAttributes >> 16) & 0xF000;
            if (unixType is not (0 or 0x8000) || (entry.ExternalAttributes & (int)FileAttributes.ReparsePoint) != 0
                || entry.Length is <= 0 or > 536870912 || (total += entry.Length) > 1073741824)
                throw new InvalidDataException("Ungültiger Dateityp oder unzulässige Paketgröße.");
            var isProgram = member.StartsWith(Programs, StringComparison.Ordinal);
            if (!isProgram && member.EndsWith(".json", StringComparison.Ordinal) && entry.Length > 65536)
                throw new InvalidDataException("Die Paketinformationen sind zu groß.");
            var target = Destination(member);
            CryptoStore.SafePath(target);
            if (Directory.Exists(target)) throw new IOException($"Ein Verzeichnis belegt die Paketdatei {member}.");
            var number = files.Count.ToString(System.Globalization.CultureInfo.InvariantCulture);
            var staged = Path.Combine(stage, "new-" + number);
            using var contents = entry.Open();
            using var output = new FileStream(staged, FileMode.CreateNew, FileAccess.ReadWrite, FileShare.None);
            // Enforce limits on the actual inflated stream as well as the ZIP metadata.
            var buffer = new byte[81920];
            long remaining = entry.Length;
            while (remaining > 0)
            {
                var count = contents.Read(buffer, 0, (int)Math.Min(buffer.Length, remaining));
                if (count == 0) throw new InvalidDataException("Unvollständige Paketdatei.");
                output.Write(buffer, 0, count);
                remaining -= count;
            }
            if (contents.ReadByte() != -1) throw new InvalidDataException("Paketdatei überschreitet ihre deklarierte Größe.");
            output.Flush(true);
            output.Position = 0;
            var hash = SHA256.HashData(output);
            output.Close();
            // Third-party DLLs have their own version resources. The signed ZIP binds their
            // final Authenticode bytes and the notices to the RDP report staged before them.
            if (member == RdpReport)
                rdpHashes = ReadRdpHashes(staged);
            else if (rdpHashes != null)
            {
                if (!rdpHashes.TryGetValue(member, out var expected)
                    || !Convert.ToHexString(hash).Equals(expected, StringComparison.OrdinalIgnoreCase))
                    throw new InvalidDataException($"Die Prüfsumme von {member} stimmt nicht mit dem RDP-Prüfbericht überein.");
            }
            else if (isProgram && OperatingSystem.IsWindows())
            {
                var info = FileVersionInfo.GetVersionInfo(staged);
                if (info.ProductName != "IT-Organizer Pro" || info.ProductVersion != version)
                    throw new InvalidDataException($"Falsche Produktversion in {member}.");
            }
            if (transitionInstaller != null && member == Programs + "Organizer.Backend.exe")
            {
                using var installer = File.OpenRead(transitionInstaller);
                if (!SHA256.HashData(installer).SequenceEqual(hash))
                    throw new InvalidDataException("Bitte den Update-Helfer direkt aus dem entpackten, signierten Paket verwenden.");
            }
            if (member == "BUILD-INFO.json")
            {
                using var build = JsonDocument.Parse(File.ReadAllBytes(staged), StrictJson);
                var info = build.RootElement;
                if (info.ValueKind != JsonValueKind.Object || Api.S(info, "platform") != "windows-x64"
                    || Api.B(info, "embeddedRdp") != withRdp)
                    throw new InvalidDataException("Die Build-Informationen passen nicht zum Windows-Paket.");
            }
            if (member == "build-status.json")
            {
                using var status = JsonDocument.Parse(File.ReadAllBytes(staged), StrictJson);
                if (status.RootElement.ValueKind != JsonValueKind.Object
                    || Api.S(status.RootElement, "version") != version || Api.S(status.RootElement, "platform") != "windows-x64")
                    throw new InvalidDataException("Die Paketinformationen passen nicht zur erwarteten Ausgabe.");
            }
            files.Add((staged, target, Path.Combine(stage, "old-" + number), hash));
        }
        ready = true;
    }

    public void Apply(Action startNew)
    {
        if (!ready) throw new InvalidOperationException("Das Update wurde nicht vollständig geprüft.");
        ready = false;
        var installed = new List<(string Target, string Backup, bool Existed)>();
        var newDirectories = new List<string>();
        var pins = new List<FileStream>();
        try
        {
            foreach (var (source, target, backup, hash) in files)
            {
                CryptoStore.SafePath(source);
                CryptoStore.SafePath(target);
                var directory = Path.GetDirectoryName(target)!;
                if (!Directory.Exists(directory)) { Directory.CreateDirectory(directory); newDirectories.Add(directory); }
                bool existed = File.Exists(target);
                if (existed) File.Replace(source, target, backup);
                else File.Move(source, target);
                installed.Add((target, backup, existed));
                // ReplaceFileW needs exclusive access to the replacement. Immediately
                // pin the final path against both writing and renaming before launching.
                var pin = File.OpenRead(target);
                pins.Add(pin);
                if (!SHA256.HashData(pin).SequenceEqual(hash))
                    throw new InvalidDataException("Eine vorbereitete Paketdatei wurde verändert.");
            }
            startNew();
        }
        catch (Exception failure)
        {
            foreach (var pin in pins) pin.Dispose();
            List<Exception> errors = [];
            foreach (var (target, backup, existed) in installed.AsEnumerable().Reverse())
            {
                try
                {
                    if (existed) File.Replace(backup, target, null);
                    else File.Delete(target);
                }
                catch (Exception e) { errors.Add(e); }
            }
            foreach (var dir in newDirectories.AsEnumerable().Reverse())
                try { if (!Directory.EnumerateFileSystemEntries(dir).Any()) Directory.Delete(dir); }
                catch (IOException) { }
            if (errors.Count != 0)
            {
                keepBackup = true;
                throw new IOException($"Die vorherige Version konnte nicht vollständig wiederhergestellt werden. Sicherung: {stage}. {failure.Message} {errors[0].Message}", failure);
            }
            RollbackComplete = true;
            throw;
        }
        finally { foreach (var pin in pins) pin.Dispose(); }
    }

    public void Dispose()
    {
        try
        {
            if (!keepBackup) Directory.Delete(stage, true);
        }
        catch (IOException) { /* A scanner can temporarily hold a staged file. */ }
        finally { installLock.Dispose(); }
    }
}
