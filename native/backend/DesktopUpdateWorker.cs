using System.Diagnostics;
using System.Text;
using System.Text.Json;

namespace Organizer;

internal static class DesktopUpdateWorker
{
    static readonly TimeSpan ExitTimeout = TimeSpan.FromSeconds(45);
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
        using var limit = new CancellationTokenSource(TimeSpan.FromMinutes(7));
        var answer = await child.StandardOutput.ReadLineAsync(limit.Token);
        if (answer != "READY")
            throw new IOException(answer ?? "Update-Helfer wurde unerwartet beendet.");
        if (!stillUnlocked())
        {
            await child.StandardInput.WriteLineAsync("CANCEL");
            throw new InvalidOperationException("APP_LOCKED");
        }
        await child.StandardInput.WriteLineAsync("INSTALL");
        child.StandardInput.Close();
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
            await Updates.InstallFromChannel(frontend, Updates.Current, request.Version, request.Hash, async () =>
            {
                await Console.Out.WriteLineAsync("READY");
                await Console.Out.FlushAsync();
                if (await Console.In.ReadLineAsync().WaitAsync(ExitTimeout) != "INSTALL")
                    throw new OperationCanceledException();
                approved = true;
                await Task.WhenAll(gui.WaitForExitAsync(), backend.WaitForExitAsync()).WaitAsync(ExitTimeout);
            });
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
