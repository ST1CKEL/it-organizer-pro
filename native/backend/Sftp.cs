using System.Text.Json;
using Renci.SshNet;

namespace Organizer;

internal sealed partial class RemoteConnection
{
    CancellationTokenSource? transfer;
    const long TransferLimit = 1024L * 1024 * 1024;

    // SSH.NET has separate clients for shell and SFTP. Bind the second
    // connection to the active tab and the same confirmed key and target.
    public async Task<object> Sftp(JsonElement args)
    {
        await workspace.VerifyTeamAccess();
        using var stop = new CancellationTokenSource(TimeSpan.FromMinutes(10));
        var state = workspace.Read(data =>
        {
            lock (gate)
            {
                if (Api.S(args, "sessionId").Length == 0 || !sshSession.Equals(Api.S(args, "sessionId")))
                    throw new InvalidOperationException("Zuerst eine SSH-Sitzung öffnen.");
                RequireSsh(data);
                if (transfer != null) throw new InvalidOperationException("SFTP-Übertragung läuft.");
                var copy = Json.Clone(data);
                transfer = stop;
                return (Data: copy, Target: sshTarget!);
            }
        });
        try
        {
            var (sshClient, privateKey) = Client(state.Data, state.Target);
            using var owned = sshClient;
            using var key = privateKey;
            using var files = new SftpClient(sshClient.ConnectionInfo) { OperationTimeout = TimeSpan.FromSeconds(20) };
            var pin = state.Data.HostPins.Single(p => p.Host == state.Target.Host && p.Port == state.Target.Port);
            HostKeys.Apply(files, pin);
            var token = stop.Token;
            using var cancel = token.Register(files.Dispose);
            await files.ConnectAsync(token);
            var directory = Api.S(args, "directory");
            if (directory.Length > 4096 || directory.Any(char.IsControl))
                throw new InvalidDataException("Ungültiges Verzeichnis.");
            if (directory.Length > 0) files.ChangeDirectory(directory);
            var operation = Api.S(args, "operation");
            if (operation == "list")
            {
                var entries = new List<object>();
                bool truncated = false;
                await foreach (var item in files.ListDirectoryAsync(".", token))
                {
                    if (item.Name is "." or ".." || !SafeLeaf(item.Name)) continue;
                    if (entries.Count == 2000) { truncated = true; break; }
                    entries.Add(new { name = item.Name, directory = item.IsDirectory, file = item.IsRegularFile, size = item.Length });
                }
                return new { directory = files.WorkingDirectory, entries, truncated };
            }
            if (operation is not ("upload" or "download"))
                throw new InvalidDataException("Unbekannte SFTP-Aktion.");
            var local = Api.S(args, "path");
            if (!Path.IsPathFullyQualified(local)) throw new InvalidDataException("Lokale Datei auswählen.");
            CryptoStore.SafePath(local);
            workspace.CheckExportPath(local);
            var upload = operation == "upload";
            var name = upload ? Path.GetFileName(local) : Api.S(args, "name");
            if (!SafeLeaf(name)) throw new InvalidDataException("Ungültiger Dateiname.");
            var temp = ".itop-" + Guid.NewGuid().ToString("N") + ".part";
            token.ThrowIfCancellationRequested();
            long size;
            if (upload)
            {
                if (files.Exists(name)) throw new IOException("Die Zieldatei existiert bereits.");
                using var input = File.OpenRead(local);
                if (input.Length > TransferLimit) throw new IOException("Maximale Dateigröße ist 1 GiB.");
                using var output = files.Open(temp, FileMode.CreateNew, FileAccess.Write);
                try
                {
                    size = await Copy(input, output, token);
                    output.Close();
                    token.ThrowIfCancellationRequested();
                    files.RenameFile(temp, name);
                }
                catch
                {
                    try { output.Close(); files.DeleteFile(temp); } catch { }
                    throw;
                }
            }
            else
            {
                if (File.Exists(local)) throw new IOException("Die Zieldatei existiert bereits.");
                var remote = files.Get(name);
                if (!remote.IsRegularFile || remote.IsSymbolicLink || remote.Length > TransferLimit)
                    throw new IOException("Eine reguläre Datei bis 1 GiB auswählen.");
                using var input = files.OpenRead(name);
                var staging = Path.Combine(Path.GetDirectoryName(local)!, temp);
                var options = new FileStreamOptions { Mode = FileMode.CreateNew, Access = FileAccess.Write, Share = FileShare.None };
                if (!OperatingSystem.IsWindows()) options.UnixCreateMode = UnixFileMode.UserRead | UnixFileMode.UserWrite;
                using var output = new FileStream(staging, options);
                try
                {
                    size = await Copy(input, output, token);
                    output.Close();
                    if (size != remote.Length) throw new IOException("Dateigröße während der Übertragung geändert.");
                    token.ThrowIfCancellationRequested();
                    File.Move(staging, local);
                }
                finally
                {
                    output.Close();
                    File.Delete(staging);
                }
            }
            return new { directory = files.WorkingDirectory, operation, size };
        }
        finally
        {
            lock (gate) if (transfer == stop) transfer = null;
        }
    }

    static bool SafeLeaf(string name) =>
        name.Length is > 0 and <= 255 && name is not ("." or "..") &&
        !name.Any(c => char.IsControl(c) || c is '/' or '\\' or ':');

    static async Task<long> Copy(Stream source, Stream destination, CancellationToken token)
    {
        byte[] buffer = new byte[65536];
        long total = 0;
        try
        {
            while (await source.ReadAsync(buffer, token) is int read && read > 0)
            {
                if ((total += read) > TransferLimit)
                    throw new IOException("Maximale Dateigröße ist 1 GiB.");
                await destination.WriteAsync(buffer.AsMemory(0, read), token);
            }
            return total;
        }
        finally { Array.Clear(buffer); }
    }
}
