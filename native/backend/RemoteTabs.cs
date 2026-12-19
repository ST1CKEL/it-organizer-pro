using System.Text.Json;

namespace Organizer;

// Each tab owns its own inputs, transports and cancellation lifetime. The original
// single-session RPC remains available to callers that omit "parallel".
public sealed class RemoteSessions(Workspace workspace) : IDisposable
{
    readonly object gate = new();
    readonly RemoteConnection legacy = new(workspace);
    readonly Dictionary<string, (string Kind, RemoteConnection Connection)> sessions = [];
    readonly Dictionary<string, RemoteConnection> connecting = [];

    public Task<object> OpenSsh(string id, int columns = 120, int rows = 36, bool parallel = false, string mcpBinding = "") =>
        Open("ssh", parallel, c => c.OpenSsh(id, columns, rows, mcpBinding));

    public Task<object> OpenVnc(JsonElement a) =>
        Open("vnc", Api.B(a, "parallel"), c => c.OpenVnc(a));

    async Task<object> Open(string kind, bool parallel, Func<RemoteConnection, Task<object>> open)
    {
        if (!parallel) return await open(legacy);
        var connection = new RemoteConnection(workspace);
        lock (gate)
        {
            if (sessions.Count + connecting.Count >= 12)
                throw new InvalidOperationException("Bitte zuerst einen SSH- oder VNC-Tab schließen.");
            if (!connecting.TryAdd(kind, connection))
                throw new InvalidOperationException("Verbindungsaufbau läuft bereits.");
        }
        try
        {
            var result = await open(connection);
            var id = connection.SessionId;
            lock (gate)
            {
                if (connecting.GetValueOrDefault(kind) != connection || id.Length == 0)
                    throw new OperationCanceledException();
                sessions.Add(id, (kind, connection));
                connecting.Remove(kind);
            }
            return result;
        }
        catch
        {
            lock (gate)
                if (connecting.GetValueOrDefault(kind) == connection)
                    connecting.Remove(kind);
            connection.Dispose();
            throw;
        }
    }

    RemoteConnection Find(JsonElement args, string kind)
    {
        var id = Api.S(args, "sessionId");
        lock (gate)
            return sessions.TryGetValue(id, out var item) && item.Kind == kind ? item.Connection : legacy;
    }

    public object Resize(JsonElement a) => Find(a, "ssh").Resize(a);
    public Task<object> Sftp(JsonElement a) => Find(a, "ssh").Sftp(a);
    public object SshIo(JsonElement a) => Io(a, "ssh", c => c.SshIo(a));
    public object VncIo(JsonElement a) => Io(a, "vnc", c => c.VncIo(a));

    object Io(JsonElement a, string kind, Func<RemoteConnection, object> read)
    {
        var connection = Find(a, kind);
        try { return read(connection); }
        catch
        {
            if (connection != legacy) Close(kind, Api.S(a, "sessionId"));
            throw;
        }
        finally
        {
            if (connection != legacy && connection.SessionId.Length == 0)
                Close(kind, Api.S(a, "sessionId"));
        }
    }

    public void ProfileChanged(string serverId)
    {
        legacy.ProfileChanged(serverId);
        KeyValuePair<string, (string Kind, RemoteConnection Connection)>[] copy;
        lock (gate) copy = sessions.Where(p => p.Value.Kind == "vnc").ToArray();
        foreach (var (id, tab) in copy)
        {
            tab.Connection.ProfileChanged(serverId);
            if (tab.Connection.SessionId.Length == 0) Close("vnc", id);
        }
    }

    public void Close(string kind, string? sessionId = null, bool pendingOnly = false)
    {
        List<RemoteConnection> removed = [];
        lock (gate)
        {
            if ((pendingOnly || sessionId == null) && connecting.Remove(kind, out var opening))
                removed.Add(opening);
            if (!pendingOnly)
                foreach (var (id, item) in sessions.ToArray())
                    if (item.Kind == kind && (sessionId == null || id == sessionId))
                    {
                        removed.Add(item.Connection);
                        sessions.Remove(id);
                    }
        }
        foreach (var connection in removed) connection.Dispose();
        if (!pendingOnly) legacy.Close(kind, sessionId);
    }

    public void Dispose()
    {
        Close("ssh");
        Close("vnc");
    }
}
