using System.Runtime.InteropServices;
using System.Security.Cryptography;

namespace Organizer;

internal static class MacTouchId
{
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    delegate int TouchId(int operation, byte[]? id, byte[]? input, int size, [Out] byte[]? output, int capacity);

    static readonly TouchId? call = Load();

    static TouchId? Load()
    {
        if (!OperatingSystem.IsMacOS()) return null;
        // Never search PATH, DYLD paths or the working directory for a key provider.
        var bin = new DirectoryInfo(AppContext.BaseDirectory);
        var dir = bin.Name == "MacOS" && bin.Parent?.Name == "Contents"
            ? Path.Combine(bin.Parent.FullName, "Frameworks") : bin.FullName;
        if (!NativeLibrary.TryLoad(Path.Combine(dir, "libitop-touch-id.dylib"), out var library))
            return null;
        if (NativeLibrary.TryGetExport(library, "itop_touch_id", out var function))
            return Marshal.GetDelegateForFunctionPointer<TouchId>(function);
        NativeLibrary.Free(library);
        return null;
    }

    internal static bool Available => call?.Invoke(0, null, null, 0, null, 0) == 0;

    internal static Task<byte[]> Protect(Guid id, byte[] key) => Run(1, id, key);
    internal static Task<byte[]> Unprotect(Guid id, byte[] binding) => Run(2, id, binding);

    static Task<byte[]> Run(int operation, Guid id, byte[] input) => Task.Run(() =>
    {
        var buffer = new byte[operation == 1 ? 8192 : 32];
        try
        {
            var count = call?.Invoke(operation, id.ToByteArray(), input, input.Length, buffer, buffer.Length) ?? -1;
            if (count <= 0 || count > buffer.Length || operation == 2 && count != 32)
                throw new InvalidOperationException("Touch ID abgebrochen oder nicht verfügbar. Master-Passphrase verwenden.");
            return buffer[..count];
        }
        finally { CryptographicOperations.ZeroMemory(buffer); }
    });
}
