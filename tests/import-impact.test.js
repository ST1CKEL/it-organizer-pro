import test from 'node:test';
import assert from 'node:assert/strict';
import { serverContents, serverReplacementImpact } from '../import-impact.js';

const data = { servers: [
  { id: 'local-one', name: 'production', notes: [
    { id: 'one', attachments: [{ id: 'file-a' }, { id: 'file-b' }] },
    { id: 'two', archived: true, attachments: [{ id: 'file-c' }] },
  ], repositories: [{ id: 'repo' }], history: [{ text: 'created' }, { text: 'changed' }] },
  { id: 'same-id', name: 'old-name', notes: [] },
] };

test('replacement impact includes archived notes and every attachment association', () => {
  assert.deepEqual(serverContents(data.servers[0]), {
    notes: 2, archivedNotes: 1, repositories: 1, attachments: 3, history: 2,
  });
});

test('JSON preview follows the actual first ID-or-name replacement rule', () => {
  const impact = serverReplacementImpact(data, { id: 'same-id', name: 'production' }, true);
  assert.equal(impact.id, 'local-one');
  assert.equal(impact.name, 'production');
  assert.equal(impact.notes, 2);
});

test('encrypted packages match server IDs only, never equal names or key collisions', () => {
  assert.equal(serverReplacementImpact(data, { id: 'new-id', name: 'production' }), null);
  assert.equal(serverReplacementImpact(data, { id: 'same-id', name: 'production' }).id, 'same-id');
  assert.equal(serverReplacementImpact(data, { name: 'production', conflict: true }), null);
});

test('missing optional collections produce accurate zero counts without changing the server', () => {
  const server = { id: 'empty', name: 'empty', notes: [] };
  assert.deepEqual(serverContents(server), {
    notes: 0, archivedNotes: 0, repositories: 0, attachments: 0, history: 0,
  });
  assert.deepEqual(server, { id: 'empty', name: 'empty', notes: [] });
});
