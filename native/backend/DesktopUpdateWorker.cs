using System.Diagnostics;
using System.Globalization;
using System.Text;
using System.Text.Json;

namespace Organizer;

internal static class DesktopUpdateWorker
{
    static readonly TimeSpan ExitTimeout = TimeSpan.FromSeconds(45);
    // Include the worker's independent catalog check and local staging time.
    static readonly TimeSpan WorkerIdleTimeout = Updates.DownloadIdleTimeout + TimeSpan.FromMinutes(1);
    sealed record Request(int FrontendPid, int BackendPid, string Version, string Hash);

    public static async Task Start(string worker, int frontendPid, int backendPid, string version,
        string hash, string workspace, Func<bool> stillUnlocked)
    {
        var start = new ProcessStartInfo(worker)
        {
            UseShellExecute = false, CreateNoWindow = true,
            RedirectStandardInput = true, RedirectStandardOutput = true,
            StandardInputEncoding = new UTF8Encoding(false), StandardOutputEncoding = Encoding.UTF8,
            WorkingDirectory = Path.GetDirectoryName(worker)!,
        };
        start.ArgumentList.Add("--update-worker");
        start.Environment["ITOP_DATA_DIR"] = workspace;
        using var child = Process.Start(start) ?? throw new IOException("Update-Helfer konnte nicht starten.");
        await child.StandardInput.WriteLineAsync(JsonSerializer.Serialize(new Request(frontendPid, backendPid, version, hash)));
        await WaitForReady(child.StandardOutput, child.StandardInput, stillUnlocked, WorkerIdleTimeout);
        child.StandardInput.Close();
    }

    internal static async Task WaitForReady(TextReader output, TextWriter input, Func<bool> stillUnlocked,
        TimeSpan idleTimeout)
    {
        using var lines = new BoundedLineReader(output, 4096);
        var received = 0;
        while (true)
        {
            using var idle = new CancellationTokenSource(idleTimeout);
            string? answer;
            try { answer = await lines.Read(idle.Token); }
            catch (OperationCanceledException e) when (idle.IsCancellationRequested)
            {
                throw new TimeoutException("Der Update-Helfer meldet keinen Fortschritt mehr.", e);
            }
            if (answer == null) throw new IOException("Update-Helfer wurde unerwartet beendet.");
            const string prefix = "PROGRESS ";
            if (answer.StartsWith(prefix, StringComparison.Ordinal))
            {
                if (!int.TryParse(answer.AsSpan(prefix.Length), NumberStyles.None, CultureInfo.InvariantCulture, out var count)
                    || count <= received || count > Updates.MaximumPackageBytes)
                    throw new InvalidDataException("Ungültiger Downloadfortschritt.");
                received = count;
            }
            else if (answer != "READY") throw new IOException(answer);

            if (!stillUnlocked())
            {
                await input.WriteLineAsync("CANCEL");
                throw new InvalidOperationException("APP_LOCKED");
            }
            // Progress never authorizes installation. Only READY follows verification and staging.
            await input.WriteLineAsync(answer == "READY" ? "INSTALL" : "CONTINUE");
            if (answer == "READY") return;
        }
    }

    static async Task Confirm(string message, string expected)
    {
        await Console.Out.WriteLineAsync(message);
        await Console.Out.FlushAsync();
        // Console.In is synchronized and its ReadLineAsync can block the caller.
        if (await Task.Run(Console.ReadLine).WaitAsync(ExitTimeout) != expected)
            throw new OperationCanceledException();
    }

    public static async Task<int> RunWorker()
    {
        bool approved = false;
        try
        {
            if ((!OperatingSystem.IsWindows() && !OperatingSystem.IsLinux()) || !Console.IsInputRedirected || !Console.IsOutputRedirected)
                throw new InvalidOperationException("Bitte das Update in der App starten.");
            var request = JsonSerializer.Deserialize<Request>(await Console.In.ReadLineAsync() ?? "")
                ?? throw new InvalidDataException("Ungültiger Update-Auftrag.");
            using var gui = Process.GetProcessById(request.FrontendPid);
            using var backend = Process.GetProcessById(request.BackendPid);
            var frontend = OperatingSystem.IsLinux() ? LinuxUpdateInstaller.CheckPair(gui, backend) : WindowsUpdateInstaller.CheckPair(gui, backend);
            long lastProgress = 0;
            async Task Report(int received)
            {
                if (lastProgress != 0 && Stopwatch.GetElapsedTime(lastProgress) < TimeSpan.FromSeconds(1)) return;
                await Confirm("PROGRESS " + received.ToString(CultureInfo.InvariantCulture), "CONTINUE");
                lastProgress = Stopwatch.GetTimestamp();
            }
            await Updates.InstallFromChannel(frontend, Updates.Current, request.Version, request.Hash, async () =>
            {
                await Confirm("READY", "INSTALL");
                approved = true;
                await Task.WhenAll(gui.WaitForExitAsync(), backend.WaitForExitAsync()).WaitAsync(ExitTimeout);
            }, Report);
            return 0;
        }
        catch (Exception e)
        {
            if (approved && OperatingSystem.IsWindows()) WindowsUpdateInstaller.ReportError(e.Message);
            else if (approved && OperatingSystem.IsLinux()) LinuxUpdateInstaller.ReportError(e.Message);
            else { try { await Console.Out.WriteLineAsync(e.Message.ReplaceLineEndings(" ")); } catch (IOException) { } }
            return 1;
        }
    }

}
