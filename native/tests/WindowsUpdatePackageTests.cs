using System.IO.Compression;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

namespace Organizer;

internal static class WindowsUpdatePackageTests
{
    internal static void Run(string testDir)
    {
        if (!WindowsRdpTransition.IsAssistant(Path.Combine(testDir, "IT-Organizer-Update-1.1.3.exe"))
            || !WindowsRdpTransition.IsAssistant("IT-Organizer-Update-1.1.3 (1).exe")
            || !WindowsRdpTransition.IsAssistant("it-organizer-update-1.1.3 (42).EXE")
            || WindowsRdpTransition.IsAssistant("IT-Organizer-Update-1.1.3 ().exe")
            || WindowsRdpTransition.IsAssistant("IT-Organizer-Update-1.1.3 (copy).exe")
            || WindowsRdpTransition.IsAssistant("IT-Organizer-Update-1.1.3 (-1).exe")
            || WindowsRdpTransition.IsAssistant("IT-Organizer-Update-1.1.3 (1).dll")
            || WindowsRdpTransition.IsAssistant("IT-Organizer-Update-1.1.2.exe")
            || WindowsRdpTransition.IsAssistant("Organizer.Backend.exe")
            || WindowsRdpTransition.IsAssistant(null))
            throw new Exception("Wrong Windows transition selected");
        const string app = "IT-Organizer-Pro";
        string[] names = ["LICENSE", "LIESMICH.md", "licenses/LICENSE", "licenses/NotoEmoji-OFL.txt",
            "licenses/SourceCodePro-LICENSE.md", "licenses/THIRD-PARTY-NOTICES.txt", "licenses/UnicodeFallback-OFL.txt",
            "BUILD-INFO.json", "build-status.json", app + "/itop-key-export.exe", app + "/itop-legacy-import.exe",
            app + "/itop-team-crypto.exe", app + "/Organizer.Backend.exe", app + "/IT-Organizer-Pro.exe"];
        var dest = Path.Combine(testDir, "portable with spaces");
        var program = Path.Combine(dest, app);
        var frontend = Path.Combine(program, "IT-Organizer-Pro.exe");
        var assembly = File.ReadAllBytes(typeof(Updates).Assembly.Location);
        byte[] Metadata(string v) => JsonSerializer.SerializeToUtf8Bytes(new { platform = "windows-x64", version = v });
        byte[] BuildInfo(bool embeddedRdp) => JsonSerializer.SerializeToUtf8Bytes(new { platform = "windows-x64", embeddedRdp });
        var before = new Dictionary<string, byte[]>();
        var next = new Dictionary<string, byte[]>();
        foreach (var name in names)
        {
            var path = Path.Combine(dest, name);
            before[name] = name == "build-status.json" ? Metadata("1.1.1") : Encoding.UTF8.GetBytes("prior " + name);
            next[name] = name == "build-status.json" ? Metadata(Updates.Current)
                : name == "BUILD-INFO.json" ? BuildInfo(false)
                : name.EndsWith(".exe") ? assembly : Encoding.UTF8.GetBytes("new " + name);
            Directory.CreateDirectory(Path.GetDirectoryName(path)!);
            File.WriteAllBytes(path, before[name]);
        }
        var vault = Path.Combine(program, "workspace.itvault");
        File.WriteAllText(vault, "encrypted data placeholder");
        byte[] Archive(string? extra = null)
        {
            using var stream = new MemoryStream();
            using (var zip = new ZipArchive(stream, ZipArchiveMode.Create, true))
            {
                foreach (var (name, bytes) in next)
                {
                    using var output = zip.CreateEntry("windows-x64/" + name).Open();
                    output.Write(bytes);
                }
                if (extra != null) zip.CreateEntry(extra);
            }
            return stream.ToArray();
        }
        void Verify(Dictionary<string, byte[]> expected)
        {
            if (File.ReadAllText(vault) != "encrypted data placeholder" ||
                expected.Any(p => !p.Value.SequenceEqual(File.ReadAllBytes(Path.Combine(dest, p.Key)))))
                throw new Exception("Install or rollback did not preserve the expected files");
        }
        var original = Archive();
        foreach (var extra in new[] { "../workspace.itvault", "windows-x64/LICENSE" })
        {
            using var tx = new WindowsUpdatePackage(frontend, "1.1.1");
            try { tx.Stage(Archive(extra), Updates.Current); throw new Exception("Unexpected ZIP member accepted"); }
            catch (InvalidDataException) { }
        }
        using (var tx = new WindowsUpdatePackage(frontend, "1.1.1"))
        {
            try { using var other = new WindowsUpdatePackage(frontend, "1.1.1"); throw new Exception("Concurrent install accepted"); }
            catch (IOException) { }
            tx.Stage(original, Updates.Current);
            try { tx.Apply(() => throw new InvalidOperationException("test-start")); throw new Exception("Expected rollback"); }
            catch (InvalidOperationException e) when (e.Message == "test-start" && tx.RollbackComplete) { }
        }
        Verify(before);
        using (var tx = new WindowsUpdatePackage(frontend, "1.1.1"))
        {
            tx.Stage(original, Updates.Current);
            var stage = Directory.GetDirectories(program, ".itop-update-*").Single();
            File.WriteAllText(Path.Combine(stage, "new-8"), "altered content");
            try { tx.Apply(() => throw new Exception("Launched altered update")); throw new Exception("Expected hash rejection"); }
            catch (InvalidDataException) when (tx.RollbackComplete) { }
        }
        Verify(before);
        using (var tx = new WindowsUpdatePackage(frontend, "1.1.1"))
        {
            tx.Stage(original, Updates.Current);
            tx.Apply(() => Verify(next));
        }
        Verify(next);
        Console.WriteLine("PASS Windows installer: full archive, concurrent install, ZIP paths, hand-off integrity, rollback, preserved data");

        var plain = new Dictionary<string, byte[]>(next);
        string[] rdp = ["itop-rdp.exe", "libfreerdp3.dll", "libfreerdp-client3.dll", "libwinpr3.dll",
            "libwinpthread-1.dll", "libcrypto-3-x64.dll", "libssl-3-x64.dll"];
        const string report = "RDP-BUILD.json", notices = app + "/RDP-NOTICES.txt";
        foreach (var name in rdp) next[app + "/" + name] = Encoding.UTF8.GetBytes($"third-party version {name}");
        next[notices] = "reviewed notices"u8.ToArray();
        next["BUILD-INFO.json"] = BuildInfo(true);
        string Hash(string name) => Convert.ToHexStringLower(SHA256.HashData(next[name]));
        var hashes = rdp.ToDictionary(name => name, name => new { sha256 = Hash(app + "/" + name) });
        byte[] Report(params string[] problems) => JsonSerializer.SerializeToUtf8Bytes(new
        {
            platform = "windows-x64", files = hashes, problems, noticesSha256 = Hash(notices),
        });
        next[report] = Report();
        var withRdp = Archive();
        var installer = typeof(Updates).Assembly.Location;
        WindowsUpdatePackage Transaction() => new(frontend, Updates.Current);
        void Reject(byte[] bytes, string? helper = null)
        {
            using var tx = Transaction();
            try { tx.Stage(bytes, Updates.Current, helper); throw new Exception("Invalid update accepted"); }
            catch (InvalidDataException) { }
            try { tx.Apply(() => throw new Exception("Incomplete update launched")); throw new Exception("Incomplete update accepted"); }
            catch (InvalidOperationException) { }
        }
        Reject(original, installer);
        Reject(withRdp, vault);
        Reject(Archive("windows-x64/" + notices));
        foreach (var member in rdp.Select(name => app + "/" + name).Append(notices).Append(report))
        {
            var valid = next[member];
            next.Remove(member);
            Reject(Archive());
            next[member] = member == report ? Report("unreviewed") : "changed"u8.ToArray();
            Reject(Archive());
            next[member] = valid;
        }
        next["BUILD-INFO.json"] = BuildInfo(false);
        Reject(Archive());
        next["BUILD-INFO.json"] = BuildInfo(true);
        var collision = Path.Combine(program, "libssl-3-x64.dll");
        File.WriteAllText(collision, "unrelated");
        Reject(withRdp, installer);
        Reject(original);
        if (File.ReadAllText(collision) != "unrelated") throw new Exception("Overwrote a conflicting DLL");
        File.Delete(collision);
        using (var tx = Transaction())
        {
            tx.Stage(withRdp, Updates.Current, installer);
            try { tx.Apply(() => throw new InvalidOperationException("test-rdp-start")); throw new Exception("Expected rollback"); }
            catch (InvalidOperationException e) when (e.Message == "test-rdp-start" && tx.RollbackComplete) { }
        }
        Verify(plain);
        if (next.Keys.Except(plain.Keys).Any(name => File.Exists(Path.Combine(dest, name))))
            throw new Exception("New RDP files survived rollback");
        using (var tx = Transaction())
        {
            tx.Stage(withRdp, Updates.Current, installer);
            tx.Apply(() => Verify(next));
        }
        Reject(original);
        using (var tx = Transaction())
        {
            tx.Stage(withRdp, Updates.Current);
            tx.Apply(() => Verify(next));
        }
        try { WindowsRdpTransition.CheckClosedInstallation(program); throw new Exception("Accepted a non-original old program"); }
        catch (InvalidDataException) { }
        Verify(next);
        Console.WriteLine("PASS Windows RDP: signed-file inventory, complete hashes, helper binding, collisions, rollback, no partial updates");
    }
}
