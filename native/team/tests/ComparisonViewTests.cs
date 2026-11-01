using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using Organizer;

static class ComparisonViewTests
{
    public static void Run()
    {
        int passed = 0;
        void Check(bool ok, string name) { if (!ok) throw new Exception("Comparison view: " + name); passed++; Console.WriteLine("PASS comparison " + name); }
        static JsonElement Node(object value) => JsonSerializer.SerializeToElement(value, Json.Options);
        static bool Invalid(Action action) { try { action(); return false; } catch (InvalidDataException) { return true; } }
        var before = new WorkspaceData();
        for (var i = 0; i < 80; i++)
        {
            var server = new Server { Id = "server-" + i, Name = "Server " + i, Host = "192.0.2.10", Owner = "Original" };
            if (i < 6) for (var n = 0; n < 6; n++) server.Notes.Add(new() { Title = "Long documentation " + n, Text = new string('D', 500000) });
            before.Servers.Add(server);
        }
        Validation.Check(before);
        var mine = Json.Clone(before); var theirs = Json.Clone(before);
        foreach (var server in mine.Servers) server.Owner = "Mine";
        foreach (var server in theirs.Servers) server.Owner = "Theirs";
        var comparison = SharedMerge.Compare(before, mine, theirs);
        using (var counter = new Counter())
        {
            JsonSerializer.Serialize(counter, comparison, Json.Options);
            Check(counter.Length > 40_000_000, "valid documentation produces a comparison exceeding the old bridge frame limit");
        }
        var view = new TeamComparisonView(comparison); var keys = new HashSet<string>(); var conflicts = new HashSet<string>(); var seen = 0;
        for (var offset = 0; offset < comparison.Entries.Length; offset += TeamComparisonView.EntryPageSize)
        {
            var page = view.Page(offset, 0); var json = Node(page);
            Check(Encoding.UTF8.GetByteCount(json.GetRawText()) < 2_000_000, "entry page remains bounded despite unchanged multi-megabyte documentation");
            foreach (var entry in json.GetProperty("entries").EnumerateArray()) { seen++; keys.Add(entry.GetProperty("key").GetString()!); }
        }
        for (var offset = 0; offset < comparison.Conflicts.Length; offset += TeamComparisonView.ConflictPageSize)
        {
            foreach (var conflict in Node(view.Page(0, offset)).GetProperty("conflicts").EnumerateArray())
                conflicts.Add(conflict.GetProperty("key").GetString()!);
        }
        Check(seen == 80 && keys.Count == 80 && conflicts.Count == 80, "all entry and conflict pages are reachable exactly once");
        Check(Invalid(() => view.Page(-1, 0)) && Invalid(() => view.Page(80, 0)), "invalid page offsets cannot bypass bounds");
        Check(Invalid(() => view.Select(new() { [comparison.Conflicts[0].Key] = "mine", ["unknown"] = "theirs" })) && view.SelectedCount == 0,
            "invalid choice batch changes nothing");
        foreach (var batch in comparison.Conflicts.Chunk(13)) view.Select(batch.ToDictionary(c => c.Key, _ => "mine"));
        var merged = SharedMerge.Resolve(before, mine, theirs, view.Choices());
        Check(view.SelectedCount == 80 && merged.Servers.All(s => s.Owner == "Mine") && merged.Servers[0].Notes[0].Text.Length == 500000,
            "choices across pages preserve complete untruncated data on resolution");
        var unicode = new string('x', 8191) + "🔑" + string.Concat(Enumerable.Repeat("Grüße 漢字 € ", 3000));
        var textComparison = new SharedMerge.Comparison([], [new("/servers/id/notes/n/text", "servers", "Unicode", "notes.text", JsonValue.Create(unicode), JsonValue.Create(unicode), JsonValue.Create(unicode), false)]);
        var textView = new TeamComparisonView(textComparison); var reconstructed = new StringBuilder(); var position = 0;
        while (position < unicode.Length)
        {
            var value = Node(textView.Value("conflict", textComparison.Conflicts[0].Key, "mine", position));
            Check(Encoding.UTF8.GetByteCount(value.GetRawText()) < 100000, "full-value chunk remains bounded");
            reconstructed.Append(value.GetProperty("text").GetString()); position = value.GetProperty("nextOffset").GetInt32();
        }
        Check(reconstructed.ToString() == unicode && !reconstructed.ToString().Contains('\ufffd'), "full values reconstruct exactly across UTF-16 surrogate boundaries");
        var middle = Node(textView.Value("conflict", textComparison.Conflicts[0].Key, "mine", 8192));
        Check(middle.GetProperty("offset").GetInt32() == 8191 && middle.GetProperty("text").GetString()!.StartsWith("🔑", StringComparison.Ordinal),
            "an offset inside an emoji normalizes to its beginning");
        Check(Invalid(() => textView.Value("conflict", "unknown", "mine", 0)) && Invalid(() => textView.Value("conflict", textComparison.Conflicts[0].Key, "secret", 0)), "only known redacted values and sides can be read");
        var many = new SharedMerge.Comparison([], Enumerable.Range(0, 2000).Select(i => new SharedMerge.Conflict("/servers/id/" + i, "servers", "Many", "owner", null, null, null, false)).ToArray());
        var manyView = new TeamComparisonView(many);
        foreach (var batch in many.Conflicts.Chunk(100)) manyView.Select(batch.ToDictionary(c => c.Key, _ => "theirs"));
        Check(manyView.Choices().Count == 2000 && Invalid(() => manyView.Select(many.Conflicts.Take(129).ToDictionary(c => c.Key, _ => "mine"))),
            "large selections use bounded atomic batches without losing earlier pages");
        Console.WriteLine($"Comparison view: {passed} checks passed.");
    }
    sealed class Counter : Stream
    {
        long length;
        public override bool CanRead => false;
        public override bool CanSeek => false;
        public override bool CanWrite => true;
        public override long Length => length;
        public override long Position { get => length; set => throw new NotSupportedException(); }
        public override void Write(byte[] buffer, int offset, int count) => length += count;
        public override void Write(ReadOnlySpan<byte> buffer) => length += buffer.Length;
        public override void Flush() { }
        public override int Read(byte[] buffer, int offset, int count) => throw new NotSupportedException();
        public override long Seek(long offset, SeekOrigin origin) => throw new NotSupportedException();
        public override void SetLength(long value) => throw new NotSupportedException();
    }
}
