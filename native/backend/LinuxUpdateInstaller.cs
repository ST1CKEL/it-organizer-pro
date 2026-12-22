using System.Diagnostics;
using System.IO.Pipes;
using System.Runtime.Versioning;
using System.Text;

namespace Organizer;

[SupportedOSPlatform("linux")]
internal static class LinuxUpdateInstaller
{
    const string Frontend = "IT-Organizer-Pro";
    const string Backend = "Organizer.Backend";
    const string Assistant = "IT-Organizer-Update-1.1.2-linux-x86_64";
    const string HealthVariable = "ITOP_LINUX_UPDATE_STARTUP";
    static readonly TimeSpan StartupTimeout = TimeSpan.FromSeconds(45);

    internal static void RecoverAndCheck(string frontend, string version)
    {
        if (!Path.IsPathFullyQualified(frontend) || frontend != Path.GetFullPath(frontend) || Path.GetFileName(frontend) != Frontend)
            throw new InvalidDataException("Der vollständige Pfad zur installierten IT-Organizer-Pro wird benötigt.");
        LinuxUpdatePackage.RecoverIfNeeded(frontend);
        CheckVersion(frontend, version);
    }

    internal static void CheckVersion(string frontend, string version)
    {
        if (!Path.IsPathFullyQualified(frontend) || frontend != Path.GetFullPath(frontend) || Path.GetFileName(frontend) != Frontend)
            throw new InvalidDataException("Der vollständige Pfad zur installierten IT-Organizer-Pro wird benötigt.");
        var root = Path.GetDirectoryName(frontend)!;
        LinuxUpdatePackage.CheckDirectory(root);
        CryptoStore.SafePath(frontend);
        CryptoStore.SafePath(Path.Combine(root, Backend));
        if (!File.Exists(frontend) || !File.Exists(Path.Combine(root, Backend))) throw new IOException("Die Installation ist unvollständig.");
        LinuxUpdatePackage.CheckMetadata(Path.Combine(root, "BUILD-INFO.json"), version);
    }

    static string? Image(int pid) => new FileInfo($"/proc/{pid}/exe").LinkTarget;
    static string StatusField(string status, string field) =>
        status.Split('\n').Single(line => line.StartsWith(field + ":", StringComparison.Ordinal))[(field.Length + 1)..].Trim();

    internal static string CheckPair(Process gui, Process backend)
    {
        var uid = LinuxUpdatePackage.User.ToString(System.Globalization.CultureInfo.InvariantCulture);
        var frontend = Image(gui.Id) ?? throw new IOException("Der laufende Programmordner ist nicht verfügbar.");
        var status = File.ReadAllText($"/proc/{backend.Id}/status");
        if (Path.GetFileName(frontend) != Frontend || Image(backend.Id) != Path.Combine(Path.GetDirectoryName(frontend)!, Backend)
            || StatusField(status, "PPid") != gui.Id.ToString(System.Globalization.CultureInfo.InvariantCulture)
            || StatusField(status, "Uid").Split('\t').Any(u => u != uid)
            || StatusField(File.ReadAllText($"/proc/{gui.Id}/status"), "Uid").Split('\t').Any(u => u != uid))
            throw new IOException("Oberfläche und Backend müssen zur gleichen laufenden Benutzerinstallation gehören.");
        return frontend;
    }

    public static async Task StartWorker(int frontendPid, string version, string hash, string workspace, Func<bool> stillUnlocked)
    {
        using var gui = Process.GetProcessById(frontendPid);
        using var backend = Process.GetCurrentProcess();
        var frontend = CheckPair(gui, backend);
        CheckVersion(frontend, Updates.Current);
        // The worker sets up its restart pipe before replacing the bundle.
        await DesktopUpdateWorker.Start(Path.Combine(Path.GetDirectoryName(frontend)!, Backend), gui.Id,
            backend.Id, version, hash, workspace, stillUnlocked);
    }

    internal static bool IsTransition(string[] args) =>
        args.FirstOrDefault() == "--upgrade-from-1.1.0"
        || (args.Length == 0 && Path.GetFileName(Environment.ProcessPath) == Assistant);

    static List<Process> Instances(string path)
    {
        var matches = new List<Process>();
        foreach (var proc in Process.GetProcesses())
        {
            try
            {
                if (Image(proc.Id) == path) { matches.Add(proc); continue; }
            }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException) { }
            proc.Dispose();
        }
        return matches;
    }

    static bool Confirm(string message)
    {
        if (!Console.IsInputRedirected)
        {
            Console.WriteLine(message + "\nZum Fortfahren 'ja' eingeben:");
            return string.Equals(Console.ReadLine()?.Trim(), "ja", StringComparison.OrdinalIgnoreCase);
        }
        if (File.Exists("/usr/bin/kdialog")) return Dialog("/usr/bin/kdialog", "--yesno", message) == 0;
        if (File.Exists("/usr/bin/zenity")) return Dialog("/usr/bin/zenity", "--question", "--text", message) == 0;
        throw new IOException("Bitte den Update-Assistenten in einem Terminal starten.");
    }

    static int Dialog(string tool, params string[] arguments)
    {
        var start = new ProcessStartInfo(tool) { UseShellExecute = false };
        foreach (var arg in arguments) start.ArgumentList.Add(arg);
        using var child = Process.Start(start) ?? throw new IOException("Der Update-Hinweis konnte nicht geöffnet werden.");
        child.WaitForExit();
        return child.ExitCode;
    }

    internal static void ReportError(string message)
    {
        Console.Error.WriteLine(message);
        if (!Console.IsInputRedirected) return;
        try
        {
            if (File.Exists("/usr/bin/kdialog")) Dialog("/usr/bin/kdialog", "--error", message);
            else if (File.Exists("/usr/bin/zenity")) Dialog("/usr/bin/zenity", "--error", "--text", message);
        }
        catch (Exception e) when (e is IOException or System.ComponentModel.Win32Exception) { }
    }

    public static async Task<int> Transition(string[] args)
    {
        var processes = new List<Process>();
        try
        {
            if (args.Length > 2) throw new ArgumentException("Aufruf: --upgrade-from-1.1.0 [Pfad/IT-Organizer-Pro]");
            var frontend = args.Length == 2 ? args[1] : Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),
                ".local", "opt", "it-organizer-pro", Frontend);
            RecoverAndCheck(frontend, "1.1.0");
            var directory = Path.GetDirectoryName(frontend)!;
            processes.AddRange(Instances(frontend));
            if (processes.Count > 1) throw new IOException("Bitte nur eine Instanz der Version 1.1.0 geöffnet lassen.");
            if (processes.Count == 1)
            {
                var gui = processes[0];
                processes.AddRange(Instances(Path.Combine(directory, Backend)));
                if (processes.Count != 2 || CheckPair(gui, processes[1]) != frontend)
                    throw new IOException("Die laufende 1.1.0 und ihr Backend sind nicht eindeutig zugeordnet.");
                var argsOfOldBackend = File.ReadAllText($"/proc/{processes[1].Id}/cmdline").TrimEnd('\0').Split('\0');
                if (argsOfOldBackend is [_, "--data-dir", var workspace] && Path.IsPathFullyQualified(workspace))
                    Environment.SetEnvironmentVariable("ITOP_DATA_DIR", workspace);
                else if (argsOfOldBackend.Length == 1)
                    Environment.SetEnvironmentVariable("ITOP_DATA_DIR", null);
                else throw new IOException("Der Arbeitsbereich der laufenden Version ist nicht eindeutig.");
            }
            if (!Confirm($"IT-Organizer Pro 1.1.0 auf 1.1.2 aktualisieren?\n{frontend}\n\nOffene Änderungen speichern und die bisherige App schließen. Der Assistent prüft das Paket, installiert es und startet die App erneut."))
                return 1;
            Console.WriteLine("Das Update wird von stickelbroeck-labs.de geladen und geprüft.");
            await Updates.InstallFromChannel(frontend, "1.1.0", "1.1.2", null, async () =>
            {
                if (processes.Any(p => !p.HasExited))
                    Console.WriteLine("Paket geprüft. Bitte die bisherige App jetzt regulär schließen.");
                await Task.WhenAll(processes.Select(p => p.WaitForExitAsync())).WaitAsync(TimeSpan.FromMinutes(5));
            });
            Console.WriteLine("IT-Organizer Pro 1.1.2 wurde installiert und neu gestartet.");
            return 0;
        }
        catch (Exception e) { ReportError(e.Message); return 1; }
        finally { foreach (var process in processes) process.Dispose(); }
    }

    static Process Launch(string frontend, string? token = null)
    {
        // Detach stdin/stdout/stderr from the RPC/assistant pipes. The fixed shell command
        // forwards the executable as an argument and replaces itself with the real process.
        var start = new ProcessStartInfo("/bin/sh") { UseShellExecute = false, WorkingDirectory = Path.GetDirectoryName(frontend)! };
        foreach (var value in new[] { "-c", "exec \"$1\" </dev/null >/dev/null 2>&1", "itop-update", frontend })
            start.ArgumentList.Add(value);
        start.Environment.Remove("ITOP_BACKEND");
        start.Environment.Remove(HealthVariable);
        if (token != null) start.Environment[HealthVariable] = token;
        return Process.Start(start) ?? throw new IOException("Die Oberfläche konnte nicht starten.");
    }

    internal static void ConfirmStartup()
    {
        var token = Environment.GetEnvironmentVariable(HealthVariable);
        if (!Guid.TryParseExact(token, "N", out _)) return;
        Environment.SetEnvironmentVariable(HealthVariable, null);
        try
        {
            using var pipe = new NamedPipeClientStream(".", "itop-health-" + token, PipeDirection.Out, PipeOptions.CurrentUserOnly);
            pipe.Connect(2000);
            using var writer = new StreamWriter(pipe, new UTF8Encoding(false));
            writer.WriteLine(Updates.Current);
        }
        catch (Exception e) when (e is TimeoutException or IOException) { }
    }

    static void CheckNoRunningFrontend(string frontend)
    {
        var running = Instances(frontend);
        try
        {
            if (running.Count != 0) throw new IOException("Bitte alle Instanzen aus diesem Programmordner schließen und erneut versuchen.");
        }
        finally { foreach (var proc in running) proc.Dispose(); }
    }

    internal static async Task Install(string frontend, byte[] bytes, string from, string to, Func<Task> closeOldApp)
    {
        using var transaction = new LinuxUpdatePackage(frontend);
        CheckVersion(frontend, from);
        transaction.Stage(bytes, to);
        await closeOldApp();
        CheckNoRunningFrontend(frontend);
        CheckVersion(frontend, from);
        // The .NET single-file loader may reopen the original filename for
        // lazy assembly loads. Initialize System.IO.Pipes while that name
        // still identifies the running worker's own bundle.
        var token = Guid.NewGuid().ToString("N");
        using var ready = new NamedPipeServerStream("itop-health-" + token, PipeDirection.In, 1,
            PipeTransmissionMode.Byte, PipeOptions.Asynchronous | PipeOptions.CurrentUserOnly);
        using var reader = new StreamReader(ready);
        Process? launched = null;
        try
        {
            transaction.Apply(() =>
            {
                using var timeout = new CancellationTokenSource(StartupTimeout);
                launched = Launch(frontend, token);
                async Task<bool> WaitReady()
                {
                    await ready.WaitForConnectionAsync(timeout.Token);
                    return await reader.ReadLineAsync(timeout.Token) == to;
                }
                var ack = WaitReady();
                var stopped = launched.WaitForExitAsync(timeout.Token);
                try
                {
                    if (Task.WhenAny(ack, stopped).GetAwaiter().GetResult() == ack && ack.GetAwaiter().GetResult()) return;
                }
                catch (OperationCanceledException) { }
                finally { timeout.Cancel(); }
                throw new IOException("Die neue Version hat den erfolgreichen Start nicht bestätigt. Bitte ein noch geöffnetes neues Fenster schließen.");
            });
        }
        catch when (transaction.RollbackComplete)
        {
            if (launched == null || launched.HasExited) { using var restored = Launch(frontend); }
            throw;
        }
        finally { launched?.Dispose(); }
    }
}
