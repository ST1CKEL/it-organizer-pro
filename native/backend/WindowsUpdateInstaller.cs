using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Security.Cryptography;

namespace Organizer;

internal static class WindowsUpdateInstaller
{
    internal const string Frontend = "IT-Organizer-Pro.exe";
    const string Backend = "Organizer.Backend.exe";
    const string HealthVariable = "ITOP_UPDATE_STARTUP";
    static readonly TimeSpan ExitTimeout = TimeSpan.FromSeconds(45);

    internal static void CheckVersion(string frontend, string version)
    {
        CryptoStore.SafePath(frontend);
        if (!Path.GetFileName(frontend).Equals(Frontend, StringComparison.OrdinalIgnoreCase))
            throw new InvalidDataException("Bitte die installierte IT-Organizer-Pro.exe auswählen.");
        var info = FileVersionInfo.GetVersionInfo(frontend);
        if (info.ProductName != "IT-Organizer Pro" || info.ProductVersion != version)
            throw new InvalidDataException($"Die gewählte Installation muss IT-Organizer Pro {version} sein.");
    }

    static string Image(Process process)
    {
        // Open a process handle while it is alive to bind both path validation and waiting
        // to the same process, even if Windows later recycles its numeric PID.
        _ = process.Handle;
        return process.MainModule?.FileName ?? throw new IOException("Prozesspfad ist nicht lesbar.");
    }

    internal static string CheckPair(Process gui, Process backend)
    {
        string frontend = Image(gui), installedBackend = Image(backend);
        if (!Path.GetFileName(frontend).Equals(Frontend, StringComparison.OrdinalIgnoreCase)
            || !Path.Combine(Path.GetDirectoryName(frontend)!, Backend).Equals(installedBackend, StringComparison.OrdinalIgnoreCase))
            throw new InvalidOperationException("Oberfläche und Backend müssen aus demselben Programmordner laufen.");
        return frontend;
    }

    public static async Task StartWorker(int frontendPid, string version, string hash, string workspace, Func<bool> stillUnlocked)
    {
        if (!OperatingSystem.IsWindows()) throw new PlatformNotSupportedException();
        using var gui = Process.GetProcessById(frontendPid);
        using var backend = Process.GetCurrentProcess();
        CheckVersion(CheckPair(gui, backend), Updates.Current);
        var source = Image(backend);
        var cache = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "StickelbroeckLabs", "ITOrganizerProUpdater");
        CryptoStore.SafePath(cache);
        Directory.CreateDirectory(cache);
        using var input = File.OpenRead(source);
        var expected = SHA256.HashData(input);
        // Keep one verified copy outside of the running installation. A newer release
        // refreshes the same cache entry instead of accumulating executables.
        var worker = Path.Combine(cache, Backend);
        CryptoStore.SafePath(worker);
        if (!File.Exists(worker) || !SameFileHash(worker, expected))
        {
            var temp = Path.Combine(cache, Guid.NewGuid().ToString("N") + ".tmp");
            try
            {
                input.Position = 0;
                using (var output = new FileStream(temp, FileMode.CreateNew, FileAccess.Write, FileShare.None))
                    input.CopyTo(output);
                File.Move(temp, worker, true);
            }
            finally { File.Delete(temp); }
        }
        // Keep this handle through Process.Start so another writer cannot substitute the cache file.
        using var pinned = File.OpenRead(worker);
        if (!SHA256.HashData(pinned).SequenceEqual(expected))
            throw new InvalidDataException("Die Kopie des Update-Helfers ist beschädigt.");
        await DesktopUpdateWorker.Start(worker, frontendPid, backend.Id, version, hash, workspace, stillUnlocked);
    }

    static bool SameFileHash(string path, byte[] digest)
    {
        using var file = File.OpenRead(path);
        return SHA256.HashData(file).SequenceEqual(digest);
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
    static extern int MessageBoxW(nint window, string text, string title, uint flags);

    internal static void ReportError(string message) => MessageBoxW(0, message, "IT-Organizer Pro – Update", 0x10);

    static Process Launch(string frontend, string? healthToken = null)
    {
        var info = new ProcessStartInfo(frontend) { UseShellExecute = false, WorkingDirectory = Path.GetDirectoryName(frontend)! };
        info.Environment.Remove("ITOP_BACKEND");
        info.Environment.Remove(HealthVariable);
        if (healthToken != null) info.Environment[HealthVariable] = healthToken;
        return Process.Start(info) ?? throw new IOException("Die Anwendung konnte nicht gestartet werden.");
    }

    internal static void ConfirmStartup()
    {
        if (!OperatingSystem.IsWindows()) return;
        var token = Environment.GetEnvironmentVariable(HealthVariable);
        if (!Guid.TryParseExact(token, "N", out _)) return;
        Environment.SetEnvironmentVariable(HealthVariable, null);
        try { using var ready = EventWaitHandle.OpenExisting(@"Local\ITOrganizerPro-" + token); ready.Set(); }
        catch (WaitHandleCannotBeOpenedException) { }
    }

    static void LaunchAndCheck(string frontend)
    {
        if (!OperatingSystem.IsWindows()) throw new PlatformNotSupportedException();
        var token = Guid.NewGuid().ToString("N");
        using var ready = new EventWaitHandle(false, EventResetMode.ManualReset, @"Local\ITOrganizerPro-" + token);
        using var gui = Launch(frontend, token);
        var deadline = Stopwatch.StartNew();
        while (!gui.HasExited && deadline.Elapsed < ExitTimeout)
            if (ready.WaitOne(TimeSpan.FromMilliseconds(200))) return;
        if (!gui.HasExited)
        {
            gui.CloseMainWindow();
            if (!gui.WaitForExit(15000))
                throw new IOException("Die gestartete App antwortet nicht. Bitte vollständig schließen und die Update-Sicherung im Programmordner aufbewahren.");
        }
        throw new IOException("Die neue Version konnte ihren Arbeitsbereich beim Start nicht öffnen.");
    }

    internal static async Task Install(string frontend, byte[] zip, string from, string to, Func<Task> closeOldApp,
        string? transitionInstaller = null)
    {
        using var transaction = new WindowsUpdatePackage(frontend, from);
        transaction.Stage(zip, to, transitionInstaller);
        await closeOldApp();
        // Another process might have updated this directory during the download.
        CheckVersion(frontend, from);
        try
        {
            transaction.Apply(() => LaunchAndCheck(frontend));
        }
        catch when (transaction.RollbackComplete)
        {
            using var old = Launch(frontend);
            throw;
        }
    }
}
