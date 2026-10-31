namespace Organizer.Team;

internal static class TeamFiles
{
    public static void Safe(string path)
    {
        var full = Path.GetFullPath(path);
        if (OperatingSystem.IsMacOS() && full.StartsWith("/var/", StringComparison.Ordinal)) full = "/private" + full;
        if (OperatingSystem.IsMacOS() && full.StartsWith("/tmp/", StringComparison.Ordinal)) full = "/private" + full;
        for (var part = full; !string.IsNullOrEmpty(part); part = Path.GetDirectoryName(part))
        {
            var info = new FileInfo(part);
            if (info.LinkTarget is not null || info.Exists && (info.Attributes & FileAttributes.ReparsePoint) != 0)
                throw new IOException("Dateiverweise sind im Dienstspeicher nicht erlaubt.");
        }
    }
    public static void Private(string path, bool directory = false)
    {
        if (!OperatingSystem.IsWindows()) File.SetUnixFileMode(path,
            directory ? UnixFileMode.UserRead | UnixFileMode.UserWrite | UnixFileMode.UserExecute
                      : UnixFileMode.UserRead | UnixFileMode.UserWrite);
    }
    public static void Write(string path, byte[] bytes)
    {
        Safe(path);
        var pending = Path.Combine(Path.GetDirectoryName(path)!, ".pending-" + Guid.NewGuid().ToString("N"));
        try
        {
            var options = new FileStreamOptions { Mode = FileMode.CreateNew, Access = FileAccess.Write, Share = FileShare.None };
            if (!OperatingSystem.IsWindows()) options.UnixCreateMode = UnixFileMode.UserRead | UnixFileMode.UserWrite;
            using (var stream = new FileStream(pending, options))
            {
                Private(pending);
                stream.Write(bytes);
                stream.Flush(true);
            }
            File.Move(pending, path, true);
            Private(path);
        }
        finally { if (File.Exists(pending)) File.Delete(pending); }
    }
}
