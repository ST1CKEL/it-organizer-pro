using System.Formats.Tar;
using System.IO.Compression;
using System.Runtime.Versioning;
using System.Text;
using System.Text.Json;

namespace Organizer;

[SupportedOSPlatform("linux")]
internal static class LinuxUpdatePackageTests
{
    internal static void Run(string temp)
    {
        const string from = "1.1.2";
        string to = Updates.Current;
        var root = Path.Combine(temp, "portable Linux installation");
        Directory.CreateDirectory(Path.Combine(root, "licenses"));
        var frontend = Path.Combine(root, "IT-Organizer-Pro");
        var extra = Path.Combine(root, "personal-note");
        File.WriteAllText(extra, "local");
        byte[] Contents(string name, string ver) => name == "BUILD-INFO.json"
            ? JsonSerializer.SerializeToUtf8Bytes(new { platform = "linux-x64", version = ver, embeddedRdp = ver == to })
            : Encoding.UTF8.GetBytes(name + " " + ver);
        foreach (var m in LinuxUpdatePackage.Members) File.WriteAllBytes(Path.Combine(root, m), Contents(m, from));
        var oldMode = UnixFileMode.UserRead | UnixFileMode.UserExecute;
        File.SetUnixFileMode(frontend, oldMode);
        byte[] Archive(TarEntry? unexpected = null)
        {
            using var memory = new MemoryStream();
            using (var compression = new GZipStream(memory, CompressionLevel.Fastest, true))
            using (var writer = new TarWriter(compression))
            {
                foreach (var name in LinuxUpdatePackage.Members)
                    writer.WriteEntry(new GnuTarEntry(TarEntryType.RegularFile, "IT-Organizer-Pro/" + name)
                        { DataStream = new MemoryStream(Contents(name, to)) });
                if (unexpected != null) writer.WriteEntry(unexpected);
            }
            return memory.ToArray();
        }
        void Verify(string version)
        {
            if (File.ReadAllText(extra) != "local" || LinuxUpdatePackage.Members.Any(m =>
                !File.ReadAllBytes(Path.Combine(root, m)).SequenceEqual(Contents(m, version))))
                throw new Exception("Linux update changed local data or left an inconsistent installation.");
        }
        var archive = Archive();
        foreach (var entry in new TarEntry[] {
            new GnuTarEntry(TarEntryType.SymbolicLink, "IT-Organizer-Pro/extra") { LinkName = "../../escape" },
            new GnuTarEntry(TarEntryType.RegularFile, "IT-Organizer-Pro/../unowned"),
            new GnuTarEntry(TarEntryType.RegularFile, "IT-Organizer-Pro/itop-rdp")
                { DataStream = new MemoryStream(Contents("itop-rdp", to)) },
            new GnuTarEntry(TarEntryType.RegularFile, "IT-Organizer-Pro/icon.png") })
        {
            using var tx = new LinuxUpdatePackage(frontend);
            try { tx.Stage(Archive(entry), to); throw new Exception("Unsafe TAR accepted."); }
            catch (InvalidDataException) { }
        }
        using (var tx = new LinuxUpdatePackage(frontend))
        {
            try { using var other = new LinuxUpdatePackage(frontend); throw new Exception("Concurrent Linux install accepted."); }
            catch (IOException) { }
            tx.Stage(archive, to);
            try { tx.Apply(() => throw new InvalidOperationException("startup test")); throw new Exception("Rollback missing."); }
            catch (InvalidOperationException e) when (e.Message == "startup test" && tx.RollbackComplete) { }
        }
        Verify(from);
        if (File.GetUnixFileMode(frontend) != oldMode) throw new Exception("Original file mode was lost.");
        using (var tx = new LinuxUpdatePackage(frontend))
        {
            tx.Stage(archive, to);
            File.WriteAllText(Path.Combine(root, ".itop-linux-update", "new-8"), "changed");
            try { tx.Apply(() => throw new Exception("Modified file launched.")); throw new Exception("Modified file accepted."); }
            catch (InvalidDataException) when (tx.RollbackComplete) { }
        }
        Verify(from);
        // Model a terminated installer after a subset of files has been exchanged.
        var stage = Path.Combine(root, ".itop-linux-update");
        Directory.CreateDirectory(stage, UnixFileMode.UserRead | UnixFileMode.UserWrite | UnixFileMode.UserExecute);
        File.WriteAllText(Path.Combine(stage, "owner"), "it-organizer-linux-update-v1");
        foreach (var (member, i) in LinuxUpdatePackage.Members.Select((m,i) => (m,i)))
            File.Copy(Path.Combine(root, member), Path.Combine(stage, "old-" + i));
        File.WriteAllText(Path.Combine(stage, "pending"), "");
        File.WriteAllBytes(frontend + ".replacement", Contents("IT-Organizer-Pro", to));
        File.Move(frontend + ".replacement", frontend, true);
        LinuxUpdatePackage.RecoverIfNeeded(frontend);
        Verify(from);
        using (var tx = new LinuxUpdatePackage(frontend))
        {
            tx.Stage(archive, to);
            tx.Apply(() => Verify(to));
        }
        if (!File.GetUnixFileMode(frontend).HasFlag(UnixFileMode.UserExecute) || Directory.Exists(stage))
            throw new Exception("Linux launch permission or cleanup failed.");
        Console.WriteLine("PASS Linux update transaction: archive identity, permissions, concurrency, integrity, rollback and crash recovery");
    }
}
