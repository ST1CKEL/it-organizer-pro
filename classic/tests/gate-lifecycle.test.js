import test from 'node:test';
import assert from 'node:assert/strict';

let backend;
globalThis.window = { __TAURI__: { core: { invoke: (...args) => backend(...args) } }, dispatchEvent() {} };
const native = await import('../native.js');
const { ensureMaster } = await import('../gate.js');

test('an aborted status request cannot reopen a now-locked app from a stale unlocked response', async () => {
  let complete;
  native.setUnlocked(false);
  backend = async command => {
    assert.equal(command, 'master_status');
    return new Promise(resolve => { complete = resolve; });
  };
  const controller = new AbortController();
  const opening = ensureMaster({ signal: controller.signal });
  controller.abort();
  complete({ unlocked: true, exists: true });
  await assert.rejects(opening, { name: 'AbortError' });
  assert.equal(native.isUnlocked(), false);
});

test('an aborted unlock response cannot unlock or clear inputs belonging to its replacement gate', async () => {
  const originalFormData = globalThis.FormData;
  const button = { disabled: false }, password = { value: 'original password', focus() {} };
  const form = { isConnected: true, querySelectorAll: selector => selector === 'button' ? [button] : [password] };
  const app = { innerHTML: '' }, error = { textContent: 'replacement error' }, recovery = {};
  globalThis.document = {
    querySelector: selector => ({ '#app': app, '#master-form': form, '#recover-workspace': recovery, '[name="passphrase"]': password, '#master-error': error })[selector],
    querySelectorAll: () => [password],
  };
  globalThis.FormData = class { get(name) { return name === 'passphrase' ? 'original password' : null; } };
  let finishUnlock;
  backend = async command => {
    if (command === 'master_status') return { unlocked: false, exists: true };
    assert.equal(command, 'master_unlock');
    return new Promise(resolve => { finishUnlock = resolve; });
  };
  native.setUnlocked(false);
  const controller = new AbortController(), phases = [];
  try {
    const opening = ensureMaster({ signal: controller.signal, onUnlocking: value => phases.push(value) });
    const rejected = assert.rejects(opening, { name: 'AbortError' });
    while (!form.onsubmit) await Promise.resolve();
    const submission = form.onsubmit({ preventDefault() {} });
    assert.ok(finishUnlock);
    controller.abort();
    app.innerHTML = 'replacement gate';
    password.value = 'new passphrase entry';
    finishUnlock();
    await Promise.all([submission, rejected]);
    assert.equal(native.isUnlocked(), false);
    assert.equal(app.innerHTML, 'replacement gate');
    assert.equal(password.value, 'new passphrase entry');
    assert.equal(error.textContent, 'replacement error');
    assert.deepEqual(phases, [true, false]);
  } finally {
    globalThis.FormData = originalFormData;
    delete globalThis.document;
  }
});
