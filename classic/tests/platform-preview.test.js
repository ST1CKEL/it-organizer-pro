import test from 'node:test';
import assert from 'node:assert/strict';
import {initialData} from './fixtures/catalog.js';

let calls = [];
globalThis.window = { __TAURI__: { core: { invoke: async name => { calls.push(name); throw new Error('Unexpected native call'); } } } };
const { createFeatures } = await import('../features.js');

function harness(platform) {
  const data = initialData(), dialogs = [];
  return { data, dialogs, features: createFeatures({
    e: value => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('"', '&quot;'),
    icon: () => '', badge: () => '', field: () => '', select: () => '',
    data: () => data, selected: () => data.servers[0].id,
    platform: () => ({ platform, sshExecution: platform === 'linux' }),
    showDialog: (title, body) => dialogs.push({ title, body }), toast: message => { throw new Error(message); },
  }) };
}

for (const platform of ['windows', 'macos']) {
  test(`${platform} preview prevents unsupported SSH and grant actions before invoking native code`, async () => {
    calls = [];
    const { features, data, dialogs } = harness(platform);
    assert.doesNotMatch(features.aiView(data.servers[0]), /data-action="x-grant"/);
    assert.match(features.grantsView(), /noch nicht verfügbar/);
    await features.action('x-grant');
    features.connectionDialog();
    assert.equal(dialogs.length, 2);
    assert.match(dialogs[0].body, /noch nicht verfügbar/);
    assert.doesNotMatch(dialogs[1].body, /id="test-connection"/);
    assert.deepEqual(calls, []);
    assert.match(features.settingsView({ desktopUpdates: false }), /data-action="x-check-update" disabled/);
  });
}

test('Linux retains grant controls and updater availability', () => {
  const { features, data } = harness('linux');
  assert.match(features.aiView(data.servers[0]), /data-action="x-grant"/);
  assert.doesNotMatch(features.settingsView({ desktopUpdates: true }), /data-action="x-check-update" disabled/);
});
