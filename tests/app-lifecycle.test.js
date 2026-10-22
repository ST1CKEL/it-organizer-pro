import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import { createSaveState } from '../save-state.js';

// Run the actual app lifecycle against a deliberately small DOM/native fixture.
// Catalog loads stay pending so a second lock can occur in the exact window
// between a successful unlock and the first render.
const source = (await readFile(new URL('../app.js', import.meta.url), 'utf8'))
  .replace(/^import .*;\s*$/gm, '').replace(/^export \{ features \};\s*$/gm, '');
function fixture() {
  const app = { innerHTML: '', addEventListener() {}, querySelector: selector => selector === '.lock-screen' && app.innerHTML.includes('lock-screen') ? {} : null };
  const dialog = { open: false, innerHTML: '', querySelectorAll: () => [], close() {} };
  const toast = { textContent: '', classList: { remove() {} } };
  const events = new EventTarget(), gates = [], loads = [], drafts = [];
  let unlocked = false, capability = 'old-session';
  const context = vm.createContext({
    AbortController, Event, console, createSaveState,
    document: { querySelector: selector => ({ '#app': app, '#dialog': dialog, '#toast': toast })[selector] || null, addEventListener() {} },
    window: { addEventListener: (...args) => events.addEventListener(...args), dispatchEvent: event => events.dispatchEvent(event) },
    setInterval() {}, setTimeout, clearTimeout,
    isUnlocked: () => unlocked, setUnlocked: value => { unlocked = value; },
    clearCatalogSession: () => { capability = null; },
    stageCatalogDraft: data => { drafts.push({ data: structuredClone(data), capability }); capability = null; return Promise.resolve(); },
    listenNative() {}, appInfo: async () => ({}),
    loadCatalog: () => new Promise(resolve => loads.push(resolve)),
    validData: () => true,
    createProductivity:()=>({clear(){},refresh:async()=>{}}),
    createFeatures: () => ({ init() {}, refresh: async () => {}, clearSensitiveState() {} }),
    ensureMaster: options => new Promise((resolve, reject) => {
      app.innerHTML = '<main class="lock-screen">Passphrase</main>';
      options.signal.addEventListener('abort', () => reject(options.signal.reason), { once: true });
      gates.push({
        beginUnlock: () => options.onUnlocking(true),
        unlock: () => { if (options.signal.aborted) return; unlocked = true; options.onUnlocking(false); resolve(null); },
        signal: options.signal,
      });
    }),
  });
  vm.runInContext(source, context, { filename: 'app.js' });
  const flush = async () => { for (let i = 0; i < 20; i++) await Promise.resolve(); };
  return { app, toast, gates, loads, drafts, context, flush, isUnlocked: () => unlocked, lock: () => events.dispatchEvent(new Event('organizer-locked')) };
}

test('a second lock during post-unlock catalog loading cancels it and restores the gate', async () => {
  const f = fixture();
  f.gates[0].unlock();await f.flush();
  assert.equal(f.loads.length, 1);
  f.lock();await f.flush();
  assert.equal(f.gates.length, 2);
  f.gates[1].unlock();await f.flush();
  assert.equal(f.loads.length, 2);
  vm.runInContext("noteQuery='confidential search';showArchivedNotes=true;", f.context);
  f.toast.textContent = 'confidential diagnostic';
  f.lock();await f.flush();
  assert.equal(f.gates.length, 3);
  assert.equal(f.gates[1].signal.aborted, true);
  assert.equal(f.isUnlocked(), false);
  for (const complete of f.loads) complete('{"version":1,"servers":[],"keys":[]}');
  await f.flush();
  assert.match(f.app.innerHTML, /lock-screen/);
  assert.equal(vm.runInContext('data', f.context), undefined);
  assert.equal(vm.runInContext('noteQuery', f.context), '');
  assert.equal(vm.runInContext('showArchivedNotes', f.context), false);
  assert.equal(f.toast.textContent, '');
  f.lock();await f.flush();
  assert.equal(f.gates.length, 3, 'duplicate signal while waiting at the gate is deduplicated');
});

test('a lock during a pending passphrase submission aborts the old gate attempt', async () => {
  const f = fixture();
  f.gates[0].beginUnlock();
  f.lock();await f.flush();
  assert.equal(f.gates.length, 2);
  assert.equal(f.gates[0].signal.aborted, true);
  f.gates[0].unlock();await f.flush();
  assert.equal(f.isUnlocked(), false);
  assert.equal(f.loads.length, 0);
  assert.match(f.app.innerHTML, /lock-screen/);
});

test('lock captures the latest dirty catalog with its preceding capability before clearing it', async () => {
  const f = fixture();
  f.gates[0].unlock();await f.flush();
  vm.runInContext("data={servers:[{name:'newest edit'}],keys:[]};saveState.begin();", f.context);
  f.lock();f.lock();await f.flush();
  assert.deepEqual(f.drafts, [{ data: { servers: [{ name: 'newest edit' }], keys: [] }, capability: 'old-session' }]);
  assert.equal(f.gates.length, 2, 'duplicate signals during draft staging start one new gate');
  assert.equal(f.isUnlocked(), false);
});
