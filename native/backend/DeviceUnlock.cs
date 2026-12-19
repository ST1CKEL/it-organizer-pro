using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

namespace Organizer;

internal interface IDeviceKeys
{
    Task<byte[]> Save(Guid id, byte[] wrappingKey);
    Task<byte[]> Read(Guid id, byte[] protectedData);
    Task Delete(Guid id);
}

public sealed partial class Workspace
{
    internal IDeviceKeys DeviceKeys { get; set; } = new PlatformKeys();
    readonly SemaphoreSlim deviceOperation = new(1, 1);
    internal string DeviceFile => Path.Combine(DirectoryPath, "device-unlock.json");
    sealed record Ticket(Guid Id, byte[] Salt, byte[] Nonce, byte[] Ciphertext, byte[] Tag, byte[] ProtectedData);

    Ticket ReadTicket()
    {
        CryptoStore.SafePath(DeviceFile);
        if (new FileInfo(DeviceFile).Length is <= 0 or > 16384) throw new InvalidDataException("Ungültige Gerätebindung.");
        var t = Json.Read<Ticket>(File.ReadAllText(DeviceFile));
        if (t.Id == Guid.Empty || t.Salt.Length != 32 || t.Nonce.Length != 12 || t.Ciphertext.Length != 32 || t.Tag.Length != 16)
            throw new InvalidDataException("Ungültige Gerätebindung.");
        return t;
    }

    // Only the wrapping key goes to the platform service. Neither the passphrase
    // nor the random vault key is a credential entry, process argument or RPC result.
    internal async Task ConfigureDevice(string password, bool enable, bool onlyIfMissing = false)
    {
        if (!await deviceOperation.WaitAsync(0)) throw new InvalidOperationException("Geräteprüfung läuft.");
        var wrapping = RandomNumberGenerator.GetBytes(32);
        var id = Guid.NewGuid();
        bool pending = false;
        try
        {
            Ticket? old = null;
            int start;
            KeyProtection slot;
            lock (gate)
            {
                Require();
                start = generation;
                VerifyMaster(password);
                slot = protection!;
                if (File.Exists(DeviceFile))
                {
                    if (onlyIfMissing) throw new InvalidOperationException("Geräteentsperrung ist bereits eingerichtet.");
                    try { old = ReadTicket(); } catch (Exception) when (!enable) { }
                }
                if (!enable) File.Delete(DeviceFile);
            }
            if (enable)
            {
                var blob = await DeviceKeys.Save(id, wrapping);
                pending = true;
                lock (gate)
                {
                    Require();
                    if (generation != start || protection != slot) throw new InvalidOperationException("APP_CONTEXT_CHANGED");
                    var ticket = new Ticket(id, slot.Salt, RandomNumberGenerator.GetBytes(12), new byte[32], new byte[16], blob);
                    using var cipher = new AesGcm(wrapping, 16);
                    cipher.Encrypt(ticket.Nonce, key!, ticket.Ciphertext, ticket.Tag, ticket.Salt);
                    CryptoStore.WriteAtomic(DeviceFile, JsonSerializer.SerializeToUtf8Bytes(ticket, Json.Options));
                    pending = false;
                }
            }
            if (old != null) await DeviceKeys.Delete(old.Id);
        }
        finally
        {
            CryptographicOperations.ZeroMemory(wrapping);
            deviceOperation.Release();
            if (pending) await DeviceKeys.Delete(id);
        }
    }

    internal async Task UnlockDevice(SystemLock? monitor)
    {
        if (!await deviceOperation.WaitAsync(0)) throw new InvalidOperationException("Geräteprüfung läuft.");
        byte[]? wrapping = null;
        var derived = new byte[32];
        try
        {
            var expected = Generation;
            if (Unlocked || !File.Exists(DeviceFile)) throw new InvalidOperationException("Geräteentsperrung ist nicht aktiviert.");
            var ticket = ReadTicket();
            wrapping = await DeviceKeys.Read(ticket.Id, ticket.ProtectedData);
            if (wrapping.Length != 32) throw new InvalidDataException("Geräteschlüssel nicht verfügbar.");
            using var cipher = new AesGcm(wrapping, 16);
            cipher.Decrypt(ticket.Nonce, ticket.Ciphertext, ticket.Tag, derived, ticket.Salt);
            void Accept()
            {
                lock (gate)
                {
                    if (generation != expected || ReadTicket().Id != ticket.Id)
                        throw new InvalidOperationException("Geräteprüfung abgelaufen. Erneut entsperren.");
                    UnlockCore("", false, derived);
                }
            }
            if (monitor is null) Accept(); else monitor.WhenActive(Accept);
        }
        catch (CryptographicException)
        {
            throw new InvalidOperationException("Gerätebindung ungültig. Mit der Master-Passphrase entsperren.");
        }
        finally
        {
            CryptographicOperations.ZeroMemory(derived);
            if (wrapping != null) CryptographicOperations.ZeroMemory(wrapping);
            deviceOperation.Release();
        }
    }

    void ForgetDevice()
    {
        if (!File.Exists(DeviceFile)) return;
        Ticket? old = null;
        try { old = ReadTicket(); } catch { }
        File.Delete(DeviceFile);
        if (old != null) _ = Task.Run(async () => { try { await DeviceKeys.Delete(old.Id); } catch { } });
    }
}

internal sealed partial class PlatformKeys : IDeviceKeys
{
    const string Action = "de.stickelbroeck.it-organizer.unlock";
    const string SecretTool = "/usr/bin/secret-tool";
    static string MacHelper => Path.Combine(AppContext.BaseDirectory, "itop-device-key");
    static readonly MacDeviceProbe Mac = new(MacHelper);
    internal static string Name => OperatingSystem.IsWindows() ? "Windows Hello" : OperatingSystem.IsMacOS() ? "Touch ID" : "Linux-Systemanmeldung";
    internal static bool Available => OperatingSystem.IsWindowsVersionAtLeast(10, 0, 22000)
        || OperatingSystem.IsMacOS() && (MacTouchId.Available || Mac.Current.TouchId)
        || OperatingSystem.IsLinux() && File.Exists(SecretTool) && File.Exists("/usr/bin/pkcheck")
            && File.Exists("/usr/share/polkit-1/actions/" + Action + ".policy")
            && !string.IsNullOrEmpty(Environment.GetEnvironmentVariable("DBUS_SESSION_BUS_ADDRESS"));

    // Status is polled every two seconds. Cache missing signature entitlements for
    // this process, but allow recovery after a temporary biometric lockout.
    internal sealed class MacDeviceProbe(string helper)
    {
        readonly Lock gate = new();
        long refreshAt;
        (bool Keychain, bool TouchId) status;

        internal (bool Keychain, bool TouchId) Current
        {
            get
            {
                lock (gate)
                {
                    if (Environment.TickCount64 < refreshAt) return status;
                    var code = Probe();
                    refreshAt = code == 10 ? long.MaxValue : Environment.TickCount64 + 30_000;
                    status = (code is 0 or 2, code == 0);
                    return status;
                }
            }
        }

        int Probe()
        {
            if (!File.Exists(helper)) return -1;
            try
            {
                using var child = Process.Start(new ProcessStartInfo(helper, "probe")
                {
                    UseShellExecute = false, RedirectStandardInput = true,
                    RedirectStandardOutput = true, RedirectStandardError = true,
                });
                if (child is null) return -1;
                child.StandardInput.Close();
                if (child.WaitForExit(1000)) return child.ExitCode;
                child.Kill();
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException
                or InvalidOperationException or System.ComponentModel.Win32Exception) { }
            return -1;
        }
    }

    public async Task<byte[]> Save(Guid id, byte[] wrappingKey)
    {
        EnsureAvailable();
        if (OperatingSystem.IsWindows()) return await Task.Run(() => Windows(wrappingKey, true));
        if (OperatingSystem.IsMacOS() && MacTouchId.Available)
            return await MacTouchId.Protect(id, wrappingKey);
        await Unix("store", id, wrappingKey);
        return [];
    }
    public async Task<byte[]> Read(Guid id, byte[] protectedData)
    {
        EnsureAvailable();
        if (OperatingSystem.IsWindows()) return await Task.Run(() => Windows(protectedData, false));
        // Existing keychain tickets have no embedded device binding.
        if (OperatingSystem.IsMacOS() && protectedData.Length > 0)
            return await MacTouchId.Unprotect(id, protectedData);
        return await Unix("lookup", id, null);
    }
    public async Task Delete(Guid id)
    {
        // Removing the binding is still possible when the sensor is unavailable.
        if (OperatingSystem.IsMacOS() ? Mac.Current.Keychain : OperatingSystem.IsLinux() && Available)
            await Unix("clear", id, null);
    }
    static void EnsureAvailable()
    {
        if (!Available) throw new InvalidOperationException("Systementsperrung ist auf diesem Gerät nicht eingerichtet.");
    }
    [DllImport("libc")] static extern uint getuid();
    static async Task<byte[]> Unix(string op, Guid id, byte[]? input)
    {
        try
        {
            if (OperatingSystem.IsMacOS()) return await Run(MacHelper, [op, id.ToString("N")], input, op == "lookup");
            if (op != "clear")
            {
                var stat = File.ReadAllText("/proc/self/stat");
                var start = stat[(stat.LastIndexOf(')') + 2)..].Split(' ')[19];
                await Run("/usr/bin/pkcheck", ["--action-id", Action, "--process", $"{Environment.ProcessId},{start},{getuid()}", "--allow-user-interaction"], null, false);
            }
            string[] args = op == "store"
                ? ["store", "--label=IT-Organizer Pro · Geräteschlüssel", "application", Action, "slot", id.ToString("N")]
                : [op, "application", Action, "slot", id.ToString("N")];
            return await Run(SecretTool, args, input, op == "lookup");
        }
        catch (Exception)
        {
            throw new InvalidOperationException("Systemprüfung abgebrochen oder Schlüsselbund nicht verfügbar. Master-Passphrase verwenden.");
        }
    }
    static async Task<byte[]> Run(string file, string[] arguments, byte[]? input, bool read)
    {
        var info = new ProcessStartInfo(file) { UseShellExecute = false, RedirectStandardInput = true, RedirectStandardOutput = true, RedirectStandardError = true };
        foreach (var arg in arguments) info.ArgumentList.Add(arg);
        using var child = Process.Start(info) ?? throw new InvalidOperationException();
        using var deadline = new CancellationTokenSource(TimeSpan.FromSeconds(90));
        using var cancel = deadline.Token.Register(() => { try { child.Kill(true); } catch { } });
        var bytes = new byte[64];
        try
        {
            if (input != null)
            {
                System.Buffers.Text.Base64.EncodeToUtf8(input, bytes, out _, out int count);
                await child.StandardInput.BaseStream.WriteAsync(bytes.AsMemory(0,count), deadline.Token);
            }
            child.StandardInput.Close();
            if (read) await child.StandardOutput.BaseStream.ReadExactlyAsync(bytes.AsMemory(0,44), deadline.Token);
            await child.WaitForExitAsync(deadline.Token);
            if (child.ExitCode != 0) throw new InvalidOperationException();
            if (!read) return [];
            if (System.Buffers.Text.Base64.DecodeFromUtf8InPlace(bytes.AsSpan(0,44), out int n) != System.Buffers.OperationStatus.Done || n != 32)
                throw new InvalidDataException();
            return bytes[..32];
        }
        finally
        {
            CryptographicOperations.ZeroMemory(bytes);
            if (!child.HasExited) { try { child.Kill(true); } catch { } }
        }
    }
}
