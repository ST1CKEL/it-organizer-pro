using System.Security.Cryptography;
using System.Text.Json;
using Organizer.Team;

namespace Organizer;

public sealed partial class Workspace
{
    public async Task<object> TeamHistory()
    {
        var work = BeginWork(); await mutations.WaitAsync(work.Cancel);
        try
        {
            TeamProfile profile;
            lock (gate)
            {
                Current(work);
                if (selectedTeam is not { Connection: "online" })
                    throw new InvalidOperationException("Für den Verlauf den Dienststand aktualisieren.");
                profile = Json.Clone(Profile(selectedTeam.Profile));
            }
            using var client = new TeamClient(profile.Address);
            TeamHistory history;
            try { history = await client.History(profile.TeamId, profile.Token, work.Cancel); }
            catch (TeamFailure exception) when (exception.Status == 401)
            { RecordTeamFailure(profile.Id, work, exception); throw; }
            lock (gate)
            {
                Current(work);
                RequireEditExpectation(profile.Id.ToString("N"), history.Revision);
                return new
                {
                    contextId = profile.Id.ToString("N"), history.Revision,
                    entries = history.Entries.Select(e => new
                    {
                        e.Revision, at = BackupDate(e.At), e.Member, e.Action, e.RestoredFrom,
                    }).ToArray(),
                };
            }
        }
        finally { mutations.Release(); }
    }

    public async Task<object> RestoreTeamRevision(long revision, bool confirmed)
    {
        if (!confirmed) throw new InvalidOperationException("Wiederherstellung des gemeinsamen Bestands ausdrücklich bestätigen.");
        var work = BeginWork(); await mutations.WaitAsync(work.Cancel);
        try
        {
            TeamProfile profile; TeamState state;
            lock (gate)
            {
                Current(work);
                (profile, state) = Administration();
                if (editExpectation.Value is not { } expected || expected.Token.Length != 0)
                    throw new InvalidOperationException("Den aktuellen Verlauf erneut aufrufen.");
                RequireEditExpectation(expected.ContextId, expected.Revision);
                if (profile.Pending is not null || revision < 1 || revision >= state.Revision)
                    throw new InvalidOperationException("Offene Vorgänge prüfen und eine frühere Revision auswählen.");
            }
            using var client = new TeamClient(profile.Address);
            TeamArchive archive;
            try { archive = await client.Archive(profile.TeamId, profile.Token, revision, work.Cancel); }
            catch (TeamFailure exception) when (exception.Status == 401)
            { RecordTeamFailure(profile.Id, work, exception); throw; }
            // Only restore shared content. An old envelope would still admit former members.
            var content = await DecodePayload(profile, archive.Ciphertext, work.Cancel);
            var plain = JsonSerializer.SerializeToUtf8Bytes(SharedPayload.From(content), Json.Options);
            byte[] cipher;
            try { cipher = await TeamCrypto.Encrypt(Recipients(state), plain, work.Cancel); }
            finally { CryptographicOperations.ZeroMemory(plain); }
            var pending = new TeamPending { Kind = "write", BaseRevision = state.Revision, RestoredFrom = revision };
            lock (gate) { Current(work); PersistPending(profile.Id, state, pending, cipher); }
            try { return await SendMemberChange(profile, state, pending, cipher, work); }
            catch (Exception exception) { RecordTeamFailure(profile.Id, work, exception); throw; }
        }
        finally { mutations.Release(); }
    }
}
