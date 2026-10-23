import test from 'node:test';
import assert from 'node:assert/strict';
import {initialData} from './fixtures/catalog.js';
import { exportItem } from '../transfers.js';

let nativeCall;
globalThis.window = { __TAURI__: { core: { invoke: (...args) => nativeCall(...args) } } };
const { createFeatures } = await import('../features.js');

function harness(data, handler) {
  const calls = [], dialogs = [];
  let saves = 0;
  const confirmation = { disabled: true, required: false, checked: false };
  const mode = { value: 'skip', addEventListener: (_, callback) => { mode.change = callback; } };
  const options = { hidden: true, querySelector: () => confirmation };
  const password = { value: '' };
  const dialog = {
    open: false,
    close() { this.open = false; },
    querySelector(selector) {
      return { '[name="mode"]': mode, '#replacement-options': options, input: password }[selector] || null;
    },
    addEventListener() {},
  };
  globalThis.document = { querySelector: selector => selector === '#dialog' ? dialog : null };
  nativeCall = async (command, args) => { calls.push({ command, args }); return handler(command, args); };
  const e = value => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('"', '&quot;');
  const features = createFeatures({
    e, icon: () => '', badge: () => '', field: () => '', select: () => '',
    data: () => data, selected: () => data.servers[0]?.id,
    showDialog: (title, body, submit) => { dialog.open = true; dialogs.push({ title, body, submit }); },
    save: async () => { saves++; return true; },
    afterImport() {}, reload: async () => {}, render() {}, toast() {},
  });
  return { features, calls, dialogs, mode, options, confirmation, saves: () => saves };
}
const form = entries => new Map(entries);

test('JSON replacement cannot mutate local notes without explicit consent, even when bypassing HTML validation', async () => {
  const data = initialData(), incoming = initialData(); incoming.servers[0].notes = [];
  const bundle = exportItem(incoming, 'server', incoming.servers[0].id);
  const h = harness(data, command => { assert.equal(command, 'pick_text_file'); return JSON.stringify(bundle); });
  await h.features.action('x-import-transfer');
  assert.match(h.dialogs[0].body, /Anhangzuordnungen/);
  h.mode.value = 'replace'; h.mode.change();
  assert.equal(h.confirmation.required, true);
  assert.equal(h.options.hidden, false);
  const before = JSON.stringify(data);
  await assert.rejects(h.dialogs[0].submit(form([['mode', 'replace']])), /ausdrücklich bestätigen/);
  assert.equal(JSON.stringify(data), before);
  assert.equal(h.saves(), 0);
  h.mode.value = 'copy'; h.mode.change();
  assert.equal(h.confirmation.required, false);
  assert.equal(h.confirmation.disabled, true);
  await h.dialogs[0].submit(form([['mode', 'replace'], ['replaceConfirmed', 'on']]));
  assert.equal(data.servers[0].notes.length, 0);
  assert.equal(h.saves(), 1);
});

test('encrypted replacement requires consent and uses server identity rather than a key conflict', async () => {
  const data = initialData();
  const h = harness(data, command => {
    if (command === 'preview_server_package') return { id: 'preview', serverId: data.servers[0].id,
      name: data.servers[0].name, serverConflict: true, keyConflict: true, keys: 1, privateKeys: 1,
      notes: 0, attachments: 0, repositories: 0, history: 0 };
    assert.equal(command, 'import_server_package'); return {};
  });
  await h.features.action('x-import-package');
  await h.dialogs[0].submit(form([['password', 'package password']]));
  assert.match(h.dialogs[1].body, /Lokaler Bestand: apps-01/);
  await assert.rejects(h.dialogs[1].submit(form([])), /ausdrücklich bestätigen/);
  assert.equal(h.calls.filter(call => call.command === 'import_server_package').length, 0);
  await h.dialogs[1].submit(form([['replaceConfirmed', 'on']]));
  assert.deepEqual(h.calls.find(call => call.command === 'import_server_package').args, { id: 'preview', replace: true });
});

test('key-only package collisions do not request or authorize replacing a local server', async () => {
  const data = initialData();
  const h = harness(data, command => {
    if (command === 'preview_server_package') return { id: 'preview', serverId: 'new-server',
      name: 'apps-01', serverConflict: false, keyConflict: true, keys: 1, privateKeys: 0,
      notes: 2, attachments: 1, repositories: 1, history: 3 };
    assert.equal(command, 'import_server_package'); return {};
  });
  await h.features.action('x-import-package');
  await h.dialogs[0].submit(form([['password', 'package password']]));
  assert.doesNotMatch(h.dialogs[1].body, /replaceConfirmed/);
  assert.match(h.dialogs[1].body, /neuer Servereintrag/);
  await h.dialogs[1].submit(form([]));
  assert.equal(h.calls.find(call => call.command === 'import_server_package').args.replace, false);
});

test('archiving an assigned key requires acknowledgment; restoring the key does not', async () => {
  const data = initialData(), key = data.keys[0];
  const h = harness(data, command => { throw new Error(`Unexpected native action: ${command}`); });
  await h.features.action('x-archive-key', { id: key.id });
  assert.match(h.dialogs[0].body, /confirmArchive/);
  assert.match(h.dialogs[0].body, /SSH-Anmeldetests und KI-Zugriffe/);
  await assert.rejects(h.dialogs[0].submit(form([])), /Auswirkungen/);
  assert.equal(Boolean(key.archived), false);
  assert.equal(h.saves(), 0);
  await h.dialogs[0].submit(form([['confirmArchive', 'on']]));
  assert.equal(key.archived, true);
  await h.features.action('x-archive-key', { id: key.id });
  assert.doesNotMatch(h.dialogs[1].body, /confirmArchive/);
  await h.dialogs[1].submit(form([]));
  assert.equal(key.archived, false);
});
