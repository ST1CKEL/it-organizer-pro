using System.Text.Json;
namespace Organizer;

internal static class DeviceUnlockTests
{
    sealed class TestProvider : IDeviceKeys
    {
        internal readonly Dictionary<Guid, byte[]> Keys = [];
        internal bool CancelSave;
        internal Action? BeforeRead;
        public Task<byte[]> Save(Guid id, byte[] wrappingKey)
        {
            if (CancelSave) throw new OperationCanceledException();
            Keys.Add(id, wrappingKey.ToArray());
            return Task.FromResult(Array.Empty<byte>());
        }
        public Task<byte[]> Read(Guid id, byte[] data) { BeforeRead?.Invoke(); return Task.FromResult(Keys[id].ToArray()); }
        public Task Delete(Guid id) { Keys.Remove(id); return Task.CompletedTask; }
    }

    static void CheckMacProbe(string directory)
    {
        if (!OperatingSystem.IsMacOS()) return;
        var helper = Path.Combine(directory, "test device helper");
        if (new PlatformKeys.MacDeviceProbe(helper).Current != (false, false))
            throw new Exception("Missing Touch ID helper reported available");
        foreach (var (command, keychain, touchId) in new[]
        {
            ("exit 0", true, true),
            ("exit 2", true, false),   // Biometric lockout still permits deletion.
            ("exit 10", false, false), // No keychain entitlement.
            ("exit 42", false, false),
            ("exec /bin/sleep 10", false, false),
        })
        {
            File.WriteAllText(helper, "#!/bin/sh\n[ \"$#\" = 1 ] && [ \"$1\" = probe ] || exit 1\n" + command + "\n");
            File.SetUnixFileMode(helper, UnixFileMode.UserRead | UnixFileMode.UserExecute);
            var probe = new PlatformKeys.MacDeviceProbe(helper);
            var started = Environment.TickCount64;
            if (probe.Current != (keychain, touchId) || Environment.TickCount64 - started > 5000)
                throw new Exception($"Unexpected Touch ID probe result or timeout for {command}");
            File.Delete(helper);
            if (probe.Current != (keychain, touchId)) throw new Exception("Uncached Touch ID probe");
        }
        Console.WriteLine("PASS Touch ID helper capability checks with simulated signatures, sensor states and timeout");
    }

    internal static async Task Run()
    {
        var path = Path.Combine(Path.GetTempPath(), "itop-device-" + Guid.NewGuid().ToString("N"));
        const string password = "only-for-local-system-test";
        var provider = new TestProvider();
        try
        {
            using var w = new Workspace(path) { DeviceKeys = provider };
            CheckMacProbe(path);
            using var monitor = new SystemLock(w);
            var api = new Api(w) { Monitor = monitor };
            var empty = JsonSerializer.SerializeToElement(new {});
            async Task Denied()
            {
                try { await api.Call("device-unlock", empty); }
                catch (InvalidOperationException) when (!w.Unlocked) { return; }
                throw new Exception("Invalid device unlock was accepted");
            }
            w.Unlock(password,true);
            try { await w.ConfigureDevice("wrong", true); throw new Exception("Enrollment without current password"); }
            catch (InvalidDataException) { }
            if (OperatingSystem.IsMacOS())
            {
                var args = JsonSerializer.SerializeToElement(new { password, enrollTouchId = true });
                w.Lock();
                provider.CancelSave = true;
                try { await api.Call("unlock", args); throw new Exception("Unexpected enrollment"); }
                catch (OperationCanceledException) when (!w.Unlocked && !File.Exists(w.DeviceFile)) { }
                provider.CancelSave = false;
                await api.Call("unlock", JsonSerializer.SerializeToElement(new { password }));
                if (!w.Unlocked || File.Exists(w.DeviceFile)) throw new Exception("Implicit Touch ID enrollment");
                w.Lock();
                await api.Call("unlock", args);
                var original = File.ReadAllText(w.DeviceFile);
                w.Lock();
                try { await api.Call("unlock", args); throw new Exception("Existing binding overwritten"); }
                catch (InvalidOperationException) when (!w.Unlocked && File.ReadAllText(w.DeviceFile) == original) { }
                await api.Call("device-unlock", empty);
                if (!w.Unlocked) throw new Exception("Touch ID enrollment failed");
                try { await MacTouchId.Unprotect(Guid.NewGuid(), [0]); throw new Exception("Malformed binding accepted"); }
                catch (InvalidOperationException) { }
                Console.WriteLine("PASS explicit Touch ID enrollment, cancellation, binding preservation and passphrase fallback");
            }
            else await w.ConfigureDevice(password,true);
            var binding = File.ReadAllText(w.DeviceFile);
            if (binding.Contains(password) || binding.Contains(Convert.ToBase64String(provider.Keys.Values.Single())))
                throw new Exception("Plaintext credential in device file");
            w.Change(d => { d.Servers.Add(new Server { Id="server1", Host="example.org", Name="test" }); return true; });
            await w.Connected("server1", "SSH", Task.FromResult<object>(new { sessionId="a" }));
            if (File.ReadAllText(Path.Combine(path,"recent.dat")).Contains("server1")) throw new Exception("Unprotected list");
            w.Lock();
            monitor.SessionChanged(true);
            await Denied();
            monitor.SessionChanged(false);
            provider.BeforeRead = w.Lock;
            await Denied();
            provider.BeforeRead = null;
            var bytes = provider.Keys.Values.Single();
            bytes[0] ^= 1;
            await Denied();
            bytes[0] ^= 1;
            await api.Call("device-unlock", empty);
            if (!w.Unlocked || JsonSerializer.SerializeToElement(w.Snapshot(),Json.Options).GetProperty("recent").GetArrayLength()!=1)
                throw new Exception("Unable to recover recent session");
            w.ClearRecent();
            if (JsonSerializer.SerializeToElement(w.Snapshot(),Json.Options).GetProperty("recent").GetArrayLength()!=0)
                throw new Exception("Recent session not cleared");
            await w.ConfigureDevice(password,false);
            w.Lock();
            await Denied();
            w.Unlock(password,false);
            await w.ConfigureDevice(password,true);
            w.ChangePassword(password,password + "new");
            w.Lock();
            await Denied();
            w.Unlock(password + "new",false);
            Console.WriteLine("PASS device enrollment, authenticated wrapping, lock races, rekey, removal and private recent sessions (test provider)");
        }
        finally { Directory.Delete(path,true); }
    }
}
