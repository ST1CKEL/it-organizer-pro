using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Runtime.Versioning;
using Microsoft.Win32.SafeHandles;

namespace Organizer;

[SupportedOSPlatform("linux")]
internal static class LinuxRdpWorker
{
    const string Resource = "Organizer.Linux.itop-rdp";
    internal static readonly bool Embedded = typeof(LinuxRdpWorker).Assembly.GetManifestResourceInfo(Resource) != null;

    // Keep one immutable executable for this backend's lifetime. Each session
    // still has a separate process. No executable cache or leftover worker
    // from a development build can replace the signed code.
    static readonly Lazy<SafeFileHandle?> Image = new(Load);
    internal static string? Executable => Image.Value is { } file ? ProcPath(file) : null;
    static string ProcPath(SafeFileHandle file) => $"/proc/self/fd/{file.DangerousGetHandle()}";

    [DllImport("libc", SetLastError = true)]
    static extern int memfd_create(string name, uint flags);
    [DllImport("libc", SetLastError = true)]
    static extern int fcntl(SafeFileHandle fd, int command, int value);

    static SafeFileHandle? Load()
    {
        const uint closeOnExec = 1, allowSealing = 2, executable = 0x10;
        const int addSeals = 1033, seal = 1, shrink = 2, grow = 4, write = 8;
        SafeFileHandle? file = null;
        try
        {
            using var source = typeof(LinuxRdpWorker).Assembly.GetManifestResourceStream(Resource);
            if (source is null) return null;
            int fd = memfd_create("itop-rdp", closeOnExec | allowSealing | executable);
            // Kernels before 6.3 reject the unknown MFD_EXEC flag with EINVAL.
            if (fd < 0 && Marshal.GetLastPInvokeError() == 22)
                fd = memfd_create("itop-rdp", closeOnExec | allowSealing);
            if (fd < 0) return null;
            file = new SafeFileHandle(fd, ownsHandle: true);
            var bytes = new byte[checked((int)source.Length)];
            source.ReadExactly(bytes);
            RandomAccess.Write(file, bytes, 0);
            File.SetUnixFileMode(file, UnixFileMode.UserRead | UnixFileMode.UserExecute);
            if (fcntl(file, addSeals, seal | shrink | grow | write) != 0 || !Probe(file)) return null;
            var ready = file;
            file = null;
            return ready;
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or Win32Exception or EntryPointNotFoundException)
        {
            return null;
        }
        finally { file?.Dispose(); }
    }

    static bool Probe(SafeFileHandle file)
    {
        // Resolve even lazily bound symbols before enabling the RDP controls.
        // No endpoint or credentials are passed to this process.
        var start = new ProcessStartInfo(ProcPath(file))
        {
            UseShellExecute = false, RedirectStandardInput = true,
            RedirectStandardOutput = true, RedirectStandardError = true,
            ArgumentList = { "--check-runtime" },
        };
        start.Environment["LD_BIND_NOW"] = "1";
        using var probe = Process.Start(start);
        if (probe is null) return false;
        probe.StandardInput.Close();
        if (probe.WaitForExit(3000)) return probe.ExitCode == 0;
        probe.Kill();
        return false;
    }
}
