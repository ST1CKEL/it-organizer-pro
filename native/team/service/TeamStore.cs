using System.Collections.Concurrent;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

namespace Organizer.Team;

public sealed class TeamStore : IDisposable
{
    public const int MaxCiphertext = 41_000_000;
    readonly object gate = new();
    readonly FileStream instance;
    readonly string directory;
    readonly byte[] bootstrapHash;
    readonly TimeProvider clock;
    // Token hashes per team, used to reject unauthenticated requests before their body is read.
    // Keyed by the file's write time and length so an outside edit to the file forces a reload.
    sealed record Access(DateTime Stamp, long Length, byte[][] Members, (Guid Id, byte[] Hash)[] Invitations);
    readonly ConcurrentDictionary<Guid, Access> access = new();
    public string BootstrapPath => Path.Combine(directory, "bootstrap.token");
    long Now => clock.GetUtcNow().ToUnixTimeSeconds();
    static TeamFailure Fail(int status, string code, string message) => new(status, code, message);
    static void Require(bool condition, string message)
    { if (!condition) throw Fail(400, "INVALID_REQUEST", message); }
    public static string NewToken() => Convert.ToHexStringLower(RandomNumberGenerator.GetBytes(32));
    public static string HashToken(string token) => Convert.ToHexStringLower(SHA256.HashData(Encoding.UTF8.GetBytes(token)));

    public TeamStore(string directory, TimeProvider? clock = null)
    {
        this.directory = Path.GetFullPath(directory);
        this.clock = clock ?? TimeProvider.System;
        TeamFiles.Safe(this.directory);
        Directory.CreateDirectory(this.directory);
        TeamFiles.Private(this.directory, true);
        TeamFiles.Safe(Path.Combine(this.directory, "service.lock"));
        instance = new FileStream(Path.Combine(this.directory, "service.lock"), FileMode.OpenOrCreate, FileAccess.ReadWrite, FileShare.None);
        TeamFiles.Private(Path.Combine(this.directory, "service.lock"));
        try
        {
            TeamFiles.Safe(BootstrapPath);
            if (!File.Exists(BootstrapPath)) TeamFiles.Write(BootstrapPath, Encoding.UTF8.GetBytes(NewToken()));
            if (new FileInfo(BootstrapPath).Length > 128) throw new IOException("Ungültiger Initialisierungsschlüssel im Dienstspeicher.");
            var token = File.ReadAllText(BootstrapPath).Trim();
            Require(TokenShape(token), "Ungültiger Initialisierungsschlüssel im Dienstspeicher.");
            bootstrapHash = SHA256.HashData(Encoding.UTF8.GetBytes(token));
            TeamFiles.Private(BootstrapPath);
        }
        catch { instance.Dispose(); throw; }
    }
    static bool TokenShape(string? value) => value is { Length: 64 } && value.All(Uri.IsHexDigit);
    static void HashShape(string? value) => Require(TokenShape(value), "Ungültiger Zugriffsschlüssel-Hash.");
    static void Name(string? name) => Require(name is { Length: >= 1 and <= 128 } && !string.IsNullOrWhiteSpace(name) && !name.Any(char.IsControl), "Name muss 1 bis 128 Zeichen ohne Steuerzeichen enthalten.");
    static void Recipient(string? value) => Require(value is { Length: 62 } && value.StartsWith("age1", StringComparison.Ordinal)
        && value[4..].All(c => "qpzry9x8gf2tvdw0s3jn54khce6mua7l".Contains(c)), "Ungültiger öffentlicher age-Empfänger.");
    static void Blob(byte[] value) => Require(value is { Length: >= 64 and <= MaxCiphertext }
        && value.AsSpan().StartsWith("age-encryption.org/v1\n"u8), "Ein begrenzter binärer age-Datenbestand ist erforderlich.");
    static void Id(Guid id) => Require(id != Guid.Empty, "Eine eindeutige Kennung ist erforderlich.");
    static void Role(TeamRole role) => Require(Enum.IsDefined(role), "Unbekannte Rolle.");
    string PathFor(Guid id) { Id(id); return Path.Combine(directory, "team-" + id.ToString("N") + ".json"); }
    Document Load(Guid id)
    {
        var path = PathFor(id); TeamFiles.Safe(path);
        if (!File.Exists(path)) throw Fail(404, "NOT_FOUND", "Gemeinsamer Bestand wurde nicht gefunden.");
        if (new FileInfo(path).Length > 64_000_000) throw new IOException("Dienstspeicher überschreitet das Größenlimit.");
        Document d;
        try
        {
            d = JsonSerializer.Deserialize<Document>(File.ReadAllBytes(path), TeamJson.Options)
                ?? throw new IOException("Dienstspeicher ist beschädigt.");
        }
        catch (JsonException) { throw new IOException("Dienstspeicher ist beschädigt."); }
        if (d.Version != 1 || d.Id != id || d.Revision < 1) throw new IOException("Unbekannter Dienstspeicher.");
        Remember(d, path);
        return d;
    }
    void Remember(Document d, string path)
    {
        var info = new FileInfo(path);
        access[d.Id] = new(info.LastWriteTimeUtc, info.Length,
            d.Members.Where(m => m.Active).Select(m => Convert.FromHexString(m.TokenHash)).ToArray(),
            d.Invitations.Where(i => !i.Cancelled).Select(i => (i.Id, Convert.FromHexString(i.TokenHash))).ToArray());
    }
    Access AccessFor(Guid id)
    {
        var path = PathFor(id);
        var info = new FileInfo(path);
        if (info.Exists && access.TryGetValue(id, out var known) && known.Stamp == info.LastWriteTimeUtc && known.Length == info.Length)
            return known;
        lock (gate) { Load(id); return access[id]; }
    }

    /// <summary>
    /// Cheap credential check that runs before the request body is read, so that clients without a
    /// valid token cannot occupy the service with large or slow uploads. The operations below
    /// authenticate again against the freshly loaded document; this check never grants access.
    /// </summary>
    public void Admit(Guid? team, Guid? invitation, string token)
    {
        if (!TokenShape(token))
            throw invitation is null ? Fail(401, "ACCESS_DENIED", "Zugang fehlt, ist abgelaufen oder wurde entzogen.")
                : Fail(401, "INVITATION_INVALID", "Einladung ist ungültig oder nicht für diesen Empfänger bestimmt.");
        var hash = SHA256.HashData(Encoding.UTF8.GetBytes(token));
        try
        {
            if (team is null)
            {
                if (!CryptographicOperations.FixedTimeEquals(hash, bootstrapHash))
                    throw Fail(401, "ACCESS_DENIED", "Initialisierungsschlüssel ist ungültig.");
                return;
            }
            var known = AccessFor(team.Value);
            if (invitation is { } invitationId)
            {
                if (!known.Invitations.Any(i => i.Id == invitationId && CryptographicOperations.FixedTimeEquals(hash, i.Hash)))
                    throw Fail(401, "INVITATION_INVALID", "Einladung ist ungültig oder nicht für diesen Empfänger bestimmt.");
            }
            else if (!known.Members.Any(m => CryptographicOperations.FixedTimeEquals(hash, m)))
                throw Fail(401, "ACCESS_DENIED", "Zugang fehlt, ist abgelaufen oder wurde entzogen.");
        }
        finally { CryptographicOperations.ZeroMemory(hash); }
    }
    void Persist(Document d)
    {
        var path = PathFor(d.Id);
        TeamFiles.Safe(path);
        var bytes = JsonSerializer.SerializeToUtf8Bytes(d, TeamJson.Options);
        if (File.Exists(path)) TeamFiles.Write(path + ".previous", File.ReadAllBytes(path));
        TeamFiles.Write(path, bytes);
        Remember(d, path);
    }

    // Archive only the existing age envelope. Membership and token hashes must
    // never be rolled back, even when restoring the first revision of a team.
    const int HistoryLimit = 12;
    string ArchivePath(Guid team, long revision) => PathFor(team) + ".age-" + revision;
    void Commit(Document current, Document draft, string member, string action, long restoredFrom = 0)
    {
        var archive = ArchivePath(current.Id, current.Revision);
        TeamFiles.Write(archive, current.Ciphertext);
        draft.History.Insert(0, new(current.Change ?? new(current.Revision, 0, "", "legacy"),
            current.Members.Where(m => m.Active).Select(m => m.Id).ToArray(),
            Convert.ToHexStringLower(SHA256.HashData(current.Ciphertext))));
        draft.Change = new(draft.Revision, Now, member, action, restoredFrom);
        if (draft.History.Count > HistoryLimit) draft.History.RemoveAt(HistoryLimit);
        Persist(draft);
        if (current.Revision <= HistoryLimit) return;
        var expired = ArchivePath(current.Id, current.Revision - HistoryLimit);
        try { TeamFiles.Safe(expired); File.Delete(expired); }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException) { }
    }

    public TeamHistory History(Guid team, string token)
    {
        lock (gate)
        {
            var d = Load(team);
            var actor = Authenticate(d, token);
            var retained = d.History.Where(r => r.Members.Contains(actor.Id)).Select(r => r.Change);
            return new(team, d.Revision, retained.Prepend(d.Change ?? new(d.Revision, 0, "", "legacy")).ToArray());
        }
    }

    static ArchiveEntry Restorable(Document d, Member actor, long revision)
    {
        Demand(actor, TeamRole.Admin);
        return d.History.SingleOrDefault(r => r.Change.Revision == revision && r.Members.Contains(actor.Id))
            ?? throw Fail(404, "REVISION_UNAVAILABLE", "Diese Revision ist nicht verfügbar.");
    }

    public TeamArchive Archive(Guid team, string token, long revision)
    {
        lock (gate)
        {
            var d = Load(team);
            var item = Restorable(d, Authenticate(d, token), revision);
            var path = ArchivePath(team, revision);
            TeamFiles.Safe(path);
            if (new FileInfo(path).Length > MaxCiphertext) throw new IOException("Archiv zu groß.");
            var bytes = File.ReadAllBytes(path);
            if (Convert.ToHexStringLower(SHA256.HashData(bytes)) != item.Digest)
                throw new IOException("Beschädigter Archivstand.");
            return new(team, revision, bytes);
        }
    }
    static Member Authenticate(Document d, string token)
    {
        if (!TokenShape(token)) throw Fail(401, "ACCESS_DENIED", "Zugang fehlt, ist abgelaufen oder wurde entzogen.");
        var hash = SHA256.HashData(Encoding.UTF8.GetBytes(token));
        var member = d.Members.FirstOrDefault(m => m.Active && CryptographicOperations.FixedTimeEquals(hash, Convert.FromHexString(m.TokenHash)));
        CryptographicOperations.ZeroMemory(hash);
        return member ?? throw Fail(401, "ACCESS_DENIED", "Zugang fehlt, ist abgelaufen oder wurde entzogen.");
    }
    static void Demand(Member member, TeamRole role)
    { if (member.Role < role) throw Fail(403, "ROLE_REQUIRED", "Die Rolle erlaubt diesen Vorgang nicht."); }
    TeamState View(Document d) => new(d.Id, d.Name, d.Revision, d.Ciphertext.ToArray(),
        d.Members.Where(m => m.Active).Select(m => new PublicMember(m.Id, m.Name, m.Role, m.Recipient)).ToArray(),
        d.Invitations.Where(i => i.MemberId == Guid.Empty && i.ExpiresAt > Now && !i.Cancelled)
          .Select(i => new PublicInvitation(i.Id, i.Name, i.Role, i.Recipient, i.ExpiresAt)).ToArray(), Now);
    static string Digest(object input) => Convert.ToHexStringLower(SHA256.HashData(JsonSerializer.SerializeToUtf8Bytes(input, TeamJson.Options)));
    static void Revision(Document d, long expected)
    { if (expected != d.Revision) throw Fail(412, "REVISION_CONFLICT", "Der Bestand wurde zwischenzeitlich geändert. Änderungen vergleichen und erneut übernehmen."); }
    CommitReceipt Change(Guid team, string token, long expected, Guid operation, string kind, object request, TeamRole role, Action<Document, Member> update)
    {
        lock (gate)
        {
            Id(operation);
            var current = Load(team); var actor = Authenticate(current, token); Demand(actor, role);
            var digest = Digest(new { expected, kind, request });
            var replay = current.Operations.Find(o => o.Actor == actor.Id && o.Id == operation);
            if (replay is not null)
            {
                Require(replay.Digest == digest, "Eine Vorgangskennung darf nicht für andere Änderungen verwendet werden.");
                return new(replay.Revision, true);
            }
            Revision(current, expected);
            var draft = TeamJson.Clone(current);
            update(draft, draft.Members.Single(m => m.Id == actor.Id));
            draft.Revision = checked(current.Revision + 1);
            draft.Operations.Add(new(operation, actor.Id, digest, draft.Revision));
            if (draft.Operations.Count > 64) draft.Operations.RemoveAt(0);
            draft.Invitations.RemoveAll(i => i.ExpiresAt < Now - 604800);
            Commit(current, draft, actor.Name, kind.Split(':')[0], request is WriteTeam write ? write.RestoredFrom : 0);
            return new(draft.Revision);
        }
    }
    public TeamState Create(CreateTeam request, string bootstrapToken)
    {
        lock (gate)
        {
            var hash = SHA256.HashData(Encoding.UTF8.GetBytes(bootstrapToken));
            var allowed = CryptographicOperations.FixedTimeEquals(hash, bootstrapHash);
            CryptographicOperations.ZeroMemory(hash);
            if (!allowed) throw Fail(401, "ACCESS_DENIED", "Initialisierungsschlüssel ist ungültig.");
            Id(request.Id); Id(request.MemberId); Name(request.Name); Name(request.MemberName);
            Recipient(request.Recipient); HashShape(request.TokenHash); Blob(request.Ciphertext);
            var digest = Digest(request);
            if (File.Exists(PathFor(request.Id)))
            {
                var existing = Load(request.Id);
                if (existing.CreationDigest != digest) throw Fail(409, "ALREADY_EXISTS", "Kennung ist bereits vergeben.");
                return View(existing);
            }
            var d = new Document { Id = request.Id, Name = request.Name, Ciphertext = request.Ciphertext.ToArray(), CreationDigest = digest };
            d.Members.Add(new() { Id = request.MemberId, Name = request.MemberName, Role = TeamRole.Admin, Recipient = request.Recipient, TokenHash = request.TokenHash.ToLowerInvariant() });
            d.Change = new(1, Now, request.MemberName, "create");
            Persist(d); return View(d);
        }
    }
    public TeamState Get(Guid id, string token)
    { lock (gate) { var d = Load(id); Authenticate(d, token); return View(d); } }
    public TeamHead Head(Guid id, string token)
    {
        lock (gate)
        {
            var d = Load(id); Authenticate(d, token);
            return new(d.Id, d.Name, d.Revision,
                d.Members.Where(m => m.Active).Select(m => new PublicMember(m.Id, m.Name, m.Role, m.Recipient)).ToArray(),
                d.Invitations.Where(i => i.MemberId == Guid.Empty && i.ExpiresAt > Now && !i.Cancelled)
                    .Select(i => new PublicInvitation(i.Id, i.Name, i.Role, i.Recipient, i.ExpiresAt)).ToArray(), Now);
        }
    }
    public CommitReceipt Write(Guid id, string token, long revision, WriteTeam request) =>
        Change(id, token, revision, request.OperationId, request.RestoredFrom == 0 ? "write" : "restore", request, TeamRole.Editor, (d, actor) =>
        {
            if (request.RestoredFrom != 0) Restorable(d, actor, request.RestoredFrom);
            Blob(request.Ciphertext); d.Ciphertext = request.Ciphertext.ToArray();
        });
    public CommitReceipt Invite(Guid id, string token, long revision, InviteMember request) =>
        Change(id, token, revision, request.OperationId, "invite", request, TeamRole.Admin, (d, _) =>
        {
            Id(request.InvitationId); Name(request.Name); Role(request.Role); Recipient(request.Recipient); HashShape(request.TokenHash); Blob(request.Ciphertext);
            Require(request.ExpiresAt >= Now + 60 && request.ExpiresAt <= Now + 604800, "Einladung muss zwischen einer Minute und sieben Tagen gültig sein.");
            Require(d.Members.Count(m => m.Active) + d.Invitations.Count(i => !i.Cancelled && i.MemberId == Guid.Empty && i.ExpiresAt > Now) < 64, "Höchstens 64 aktive Mitglieder und Einladungen.");
            Require(d.Invitations.Count < 1024 && d.Invitations.All(i => i.Id != request.InvitationId), "Einladungskennung ist bereits vergeben oder das Limit ist erreicht.");
            Require(d.Members.Count < 1024, "Das Mitgliederlimit ist erreicht. Einen neuen Arbeitsbereich anlegen.");
            Require(!d.Members.Any(m => m.Active && m.Recipient == request.Recipient)
                && !d.Invitations.Any(i => !i.Cancelled && i.MemberId == Guid.Empty && i.ExpiresAt > Now && i.Recipient == request.Recipient), "Dieser Empfänger ist bereits zugeordnet.");
            d.Invitations.Add(new() { Id = request.InvitationId, Name = request.Name, Role = request.Role, Recipient = request.Recipient, TokenHash = request.TokenHash.ToLowerInvariant(), ExpiresAt = request.ExpiresAt });
            d.Ciphertext = request.Ciphertext.ToArray();
        });
    public CommitReceipt Accept(Guid id, Guid invitationId, string invitationToken, AcceptInvitation request)
    {
        lock (gate)
        {
            Id(invitationId); Id(request.MemberId); HashShape(request.TokenHash); Recipient(request.Recipient);
            var d = Load(id); var invitation = d.Invitations.Find(i => i.Id == invitationId);
            if (!TokenShape(invitationToken) || invitation is null || invitation.Cancelled || invitation.Recipient != request.Recipient
                || !CryptographicOperations.FixedTimeEquals(SHA256.HashData(Encoding.UTF8.GetBytes(invitationToken)), Convert.FromHexString(invitation.TokenHash)))
                throw Fail(401, "INVITATION_INVALID", "Einladung ist ungültig oder nicht für diesen Empfänger bestimmt.");
            if (invitation.MemberId != Guid.Empty)
            {
                var member = d.Members.Find(m => m.Id == invitation.MemberId && m.Active);
                if (invitation.MemberId == request.MemberId && member is not null && member.TokenHash == request.TokenHash.ToLowerInvariant()) return new(d.Revision, true);
                throw Fail(410, "INVITATION_USED", "Einladung wurde bereits verwendet.");
            }
            if (invitation.ExpiresAt <= Now) throw Fail(410, "INVITATION_EXPIRED", "Einladung ist abgelaufen.");
            Require(d.Members.All(m => m.Id != request.MemberId), "Mitgliedskennung ist bereits vergeben.");
            var draft = TeamJson.Clone(d); var next = draft.Invitations.Single(i => i.Id == invitationId); next.MemberId = request.MemberId;
            draft.Members.Add(new() { Id = request.MemberId, Name = next.Name, Role = next.Role, Recipient = next.Recipient, TokenHash = request.TokenHash.ToLowerInvariant() });
            draft.Revision = checked(d.Revision + 1); Commit(d, draft, next.Name, "join"); return new(draft.Revision);
        }
    }
    public CommitReceipt Revoke(Guid id, Guid memberId, string token, long revision, MembershipChange request) =>
        Change(id, token, revision, request.OperationId, "revoke:" + memberId, request, TeamRole.Admin, (d, _) =>
        {
            Blob(request.Ciphertext);
            var member = d.Members.Find(m => m.Id == memberId && m.Active) ?? throw Fail(404, "MEMBER_NOT_FOUND", "Mitglied wurde nicht gefunden.");
            if (member.Role == TeamRole.Admin && d.Members.Count(m => m.Active && m.Role == TeamRole.Admin) == 1)
                throw Fail(409, "LAST_ADMIN", "Die letzte Administration kann nicht entfernt werden.");
            member.Active = false; d.Ciphertext = request.Ciphertext.ToArray();
        });
    public CommitReceipt CancelInvitation(Guid id, Guid invitationId, string token, long revision, MembershipChange request) =>
        Change(id, token, revision, request.OperationId, "cancel:" + invitationId, request, TeamRole.Admin, (d, _) =>
        {
            Blob(request.Ciphertext);
            var invitation = d.Invitations.Find(i => i.Id == invitationId && i.MemberId == Guid.Empty && !i.Cancelled)
                ?? throw Fail(404, "INVITATION_NOT_FOUND", "Offene Einladung wurde nicht gefunden.");
            invitation.Cancelled = true; d.Ciphertext = request.Ciphertext.ToArray();
        });
    public void Dispose() { CryptographicOperations.ZeroMemory(bootstrapHash); instance.Dispose(); }

    public sealed class Document
    {
        public int Version { get; set; } = 1;
        public Guid Id { get; set; }
        public string Name { get; set; } = "";
        public long Revision { get; set; } = 1;
        public byte[] Ciphertext { get; set; } = [];
        public string CreationDigest { get; set; } = "";
        public List<Member> Members { get; set; } = [];
        public List<Invitation> Invitations { get; set; } = [];
        public List<Operation> Operations { get; set; } = [];
        public TeamChange? Change { get; set; }
        public List<ArchiveEntry> History { get; set; } = [];
    }
    public sealed record ArchiveEntry(TeamChange Change, Guid[] Members, string Digest);
    public sealed class Member
    {
        public Guid Id { get; set; }
        public string Name { get; set; } = "";
        public TeamRole Role { get; set; }
        public string Recipient { get; set; } = "";
        public string TokenHash { get; set; } = "";
        public bool Active { get; set; } = true;
    }
    public sealed class Invitation
    {
        public Guid Id { get; set; }
        public string Name { get; set; } = "";
        public TeamRole Role { get; set; }
        public string Recipient { get; set; } = "";
        public string TokenHash { get; set; } = "";
        public long ExpiresAt { get; set; }
        public Guid MemberId { get; set; }
        public bool Cancelled { get; set; }
    }
    public sealed record Operation(Guid Id, Guid Actor, string Digest, long Revision);
}
