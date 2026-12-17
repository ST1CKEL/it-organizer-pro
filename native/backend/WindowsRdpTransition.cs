using System.Runtime.InteropServices;
using System.Runtime.Versioning;

namespace Organizer;

// 1.1.2 only accepts its original fourteen-member layout. Run the signed
// backend from the separate 1.1.3 download, never from the target directory.
internal static class WindowsRdpTransition
{
    const string From = "1.1.2";
    const string To = "1.1.3";
    const string Title = "IT-Organizer Pro – Update auf " + To;
    const string Complete = "IT-Organizer Pro " + To + " mit RDP wurde installiert und gestartet.";

    internal static bool IsAssistant(string? path)
    {
        const string prefix = "IT-Organizer-Update-" + To;
        if (!string.Equals(Path.GetExtension(path), ".exe", StringComparison.OrdinalIgnoreCase)) return false;
        var name = Path.GetFileNameWithoutExtension(path)!;
        // Browsers append a numeric suffix to repeat downloads.
        return name.Equals(prefix, StringComparison.OrdinalIgnoreCase)
            || (name.StartsWith(prefix + " (", StringComparison.OrdinalIgnoreCase) && name.EndsWith(')')
                && uint.TryParse(name.AsSpan(prefix.Length + 2, name.Length - prefix.Length - 3),
                    System.Globalization.NumberStyles.None, System.Globalization.CultureInfo.InvariantCulture, out _));
    }

    // Use the Windows common dialog directly. This assistant only needs Microsoft.NETCore.App.
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct OpenFileName
    {
        public int Size;
        public nint Owner, Instance;
        public string Filter;
        public nint CustomFilter;
        public int MaxCustomFilter, FilterIndex;
        public nint File;
        public int MaxFile;
        public nint FileTitle;
        public int MaxFileTitle;
        public nint InitialDir;
        public string Title;
        public int Flags;
        public ushort FileOffset, FileExtension;
        public nint DefaultExtension, CustomData, Hook, Template, Reserved;
        public int ReservedValue, FlagsEx;
    }

    [DllImport("comdlg32.dll", ExactSpelling = true)]
    static extern bool GetOpenFileNameW(ref OpenFileName info);

    [DllImport("comdlg32.dll", ExactSpelling = true)]
    static extern uint CommDlgExtendedError();

    [DllImport("user32.dll", ExactSpelling = true, CharSet = CharSet.Unicode)]
    static extern int MessageBoxW(nint owner, string message, string title, uint flags);

    static string? SelectFrontend()
    {
        const int chars = 32768;
        var buffer = Marshal.AllocHGlobal(chars * sizeof(char));
        try
        {
            Marshal.WriteInt16(buffer, 0);
            var dialog = new OpenFileName
            {
                Size = Marshal.SizeOf<OpenFileName>(), Title = $"IT-Organizer Pro {From} auswählen",
                File = buffer, MaxFile = chars, FilterIndex = 1,
                Filter = $"IT-Organizer Pro {From}\0{WindowsUpdateInstaller.Frontend}\0\0",
                // Explorer style, file must exist, keep current directory, hide read-only,
                // and do not add the installation path to the recent files list.
                Flags = 0x80000 | 0x1000 | 0x8 | 0x4 | 0x02000000,
            };
            if (GetOpenFileNameW(ref dialog)) return Marshal.PtrToStringUni(buffer);
            if (CommDlgExtendedError() != 0) throw new IOException("Windows konnte die Dateiauswahl nicht öffnen.");
            return null;
        }
        finally { Marshal.FreeHGlobal(buffer); }
    }

    [SupportedOSPlatform("windows")]
    internal static int RunAssistant()
    {
        int result = 0;
        var dialog = new Thread(() =>
        {
            try
            {
                var zip = Path.Combine(AppContext.BaseDirectory, $"IT-Organizer-Pro-{To}-windows-x86_64.zip");
                if (!File.Exists(zip) || !File.Exists(zip + ".minisig"))
                    throw new FileNotFoundException($"Lege {Path.GetFileName(zip)} und {Path.GetFileName(zip)}.minisig neben den Update-Assistenten.");
                var frontend = SelectFrontend();
                if (frontend == null) return;
                var question = $"IT-Organizer Pro {From} auf {To} mit RDP aktualisieren?\n\n{frontend}\n\n"
                    + "Schließe zuerst die bisherige App. Der Assistent prüft das signierte Paket, ersetzt die Programmdateien und startet die App.";
                if (MessageBoxW(0, question, Title, 0x10124) != 6) return;
                Install(frontend, zip, zip + ".minisig").GetAwaiter().GetResult();
                MessageBoxW(0, Complete, Title, 0x10040);
            }
            catch (Exception e)
            {
                MessageBoxW(0, "Update abgebrochen.\n\n" + e.Message, Title, 0x10010);
                result = 1;
            }
        });
        dialog.SetApartmentState(ApartmentState.STA);
        dialog.Start();
        dialog.Join();
        return result;
    }

    // Five programs in the published, Minisign-verified Windows x64 ZIP
    // 144726d694bd29e1d5f38aac50e635356db76fc7f4658a63731bd1ed694bd51f.
    // Do not infer ownership of local files from the version resource alone.
    static readonly Dictionary<string, string> OriginalPrograms = new()
    {
        [WindowsUpdateInstaller.Frontend] = "051f62e76f3b410c51d58663ba16571265d1a6b34ac2aec781e19a657eb08d03",
        ["Organizer.Backend.exe"] = "ca55a53b4e5ce1c48889047a8089e3fc8da35546d94c19db94b5266b4c89f50f",
        ["itop-key-export.exe"] = "17b78c05ed465d2c7a48f4dfa29b2155cf62a265f901401f1cf46c2859084718",
        ["itop-legacy-import.exe"] = "ef9d5e901f8e1929b57faeaf2ad61304aec611f35afb5bd876112802c1d3882e",
        ["itop-team-crypto.exe"] = "f1b928b73aee1ea5cd8a1930146cd13c055620865ed3c0a188513072857a32f7",
    };

    static void CheckLocalFile(string path)
    {
        if (!Path.IsPathFullyQualified(path) || Path.GetFullPath(path) != path
            || Path.GetPathRoot(path)?.Length != 3 || path.AsSpan(2).Contains(':')
            || new DriveInfo(path).DriveType is not (DriveType.Fixed or DriveType.Removable or DriveType.CDRom))
            throw new InvalidDataException("Bitte einen vollständigen lokalen Dateipfad angeben.");
        CryptoStore.SafePath(path);
        if (!File.Exists(path)) throw new FileNotFoundException($"Datei nicht gefunden: {path}");
    }

    static byte[] ReadFile(string path, int limit)
    {
        CheckLocalFile(path);
        using var file = File.OpenRead(path);
        long length = file.Length;
        if (length <= 0 || length > limit) throw new InvalidDataException("Ungültige Dateigröße für das Windows-Update.");
        var bytes = new byte[(int)length];
        file.ReadExactly(bytes);
        return bytes;
    }

    internal static void CheckClosedInstallation(string programDir)
    {
        foreach (var (name, expected) in OriginalPrograms)
        {
            string path = Path.Combine(programDir, name);
            CryptoStore.SafePath(path);
            if (!File.Exists(path)) throw new InvalidDataException($"Die Installation {From} ist unvollständig. {name} fehlt.");
            try
            {
                // Open existing files for exclusive write access without changing them.
                // Windows refuses the write handle while an EXE is mapped for execution.
                using var original = File.Open(path, FileMode.Open, FileAccess.ReadWrite, FileShare.None);
                if (!System.Security.Cryptography.SHA256.HashData(original).SequenceEqual(Convert.FromHexString(expected)))
                    throw new InvalidDataException($"{name} stimmt nicht mit der veröffentlichten Version {From} überein.");
            }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException)
            {
                throw new IOException($"Bitte IT-Organizer Pro vollständig schließen und die Schreibrechte für {name} prüfen.", e);
            }
        }
    }

    static Task Install(string frontend, string zipPath, string signaturePath)
    {
        if (!OperatingSystem.IsWindows() || Updates.Arch != "x86_64" || Updates.Current != To)
            throw new InvalidOperationException($"Dieser Übergang erfordert den Windows-x64-Helfer der Version {To}.");
        CheckLocalFile(frontend);
        var installer = Environment.ProcessPath ?? throw new IOException("Der Pfad zum Update-Helfer ist nicht verfügbar.");
        var programDir = Path.GetDirectoryName(frontend)!;
        if (programDir.Equals(Path.GetDirectoryName(installer), StringComparison.OrdinalIgnoreCase))
            throw new InvalidOperationException("Bitte die neue Version in einem separaten Ordner entpacken.");
        var signature = ReadFile(signaturePath, 12000);
        var zip = ReadFile(zipPath, 536870912);
        Updates.VerifyLocalRelease(zip, signature, To);
        WindowsUpdateInstaller.CheckVersion(frontend, From);
        return WindowsUpdateInstaller.Install(frontend, zip, From, To, () =>
        {
            // The transaction holds its install lock and all new files have passed validation.
            CheckClosedInstallation(programDir);
            return Task.CompletedTask;
        }, installer);
    }

    internal static async Task<int> Run(string frontend, string zipPath, string signaturePath)
    {
        try
        {
            await Install(frontend, zipPath, signaturePath);
            Console.WriteLine(Complete);
            return 0;
        }
        catch (Exception e)
        {
            Console.Error.WriteLine($"Windows-Update abgebrochen. {e.Message}");
            return 1;
        }
    }
}
