using System.Text.Json;
namespace Organizer;

internal static class DeviceUnlockTests
{
    sealed class TestProvider : IDeviceKeys
    {
        internal readonly Dictionary<Guid, byte[]> Keys = [];
        internal Action? BeforeRead;
        public Task<byte[]> Save(Guid id, byte[] wrappingKey) { Keys[id] = wrappingKey.ToArray(); return Task.FromResult(Array.Empty<byte>()); }
        public Task<byte[]> Read(Guid id, byte[] data) { BeforeRead?.Invoke(); return Task.FromResult(Keys[id].ToArray()); }
        public Task Delete(Guid id) { Keys.Remove(id); return Task.CompletedTask; }
    }

    internal static async Task Run()
    {
        var path = Path.Combine(Path.GetTempPath(), "itop-device-" + Guid.NewGuid().ToString("N"));
        const string password = "only-for-local-system-test";
        var provider = new TestProvider();
        try
        {
            using var w = new Workspace(path) { DeviceKeys = provider };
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
            await w.ConfigureDevice(password,true);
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
