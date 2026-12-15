import test from 'node:test';
import assert from 'node:assert/strict';
import { createSaveState } from '../save-state.js';

test('older successful save keeps the newer revision dirty and saving until it finishes', () => {
  const state = createSaveState();
  const first = state.begin();
  const second = state.begin();
  assert.deepEqual(state.state, { unsaved: true, inProgress: true, pending: 2, error: '' });
  assert.equal(state.succeed(first), false);
  assert.deepEqual(state.state, { unsaved: true, inProgress: true, pending: 1, error: '' });
  assert.equal(state.succeed(second), true);
  assert.deepEqual(state.state, { unsaved: false, inProgress: false, pending: 0, error: '' });
});

test('newer failed save remains recoverable after older success and a successful retry clears the error', () => {
  const state = createSaveState();
  const first = state.begin();
  const second = state.begin();
  state.fail(second, 'Datenträger voll');
  state.succeed(first);
  assert.deepEqual(state.state, { unsaved: true, inProgress: false, pending: 0, error: 'Datenträger voll' });
  const retry = state.begin();
  assert.equal(state.state.inProgress, true);
  assert.equal(state.succeed(retry), true);
  assert.deepEqual(state.state, { unsaved: false, inProgress: false, pending: 0, error: '' });
});

test('older failure cannot overwrite newer success or a more recent error', () => {
  const state = createSaveState();
  const first = state.begin();
  const second = state.begin();
  state.succeed(second);
  state.fail(first, 'Alter Fehler');
  assert.deepEqual(state.state, { unsaved: false, inProgress: false, pending: 0, error: '' });
  const third = state.begin();
  const fourth = state.begin();
  state.fail(fourth, 'Aktueller Fehler');
  state.fail(third, 'Überholter Fehler');
  assert.equal(state.state.error, 'Aktueller Fehler');
});

test('locking or loading another workspace detaches old save callbacks from its recovered draft', () => {
  const updates = [];
  const state = createSaveState(value => updates.push(value));
  const oldSuccess = state.begin();
  const oldFailure = state.begin();
  state.reset();
  state.reset({ unsaved: true, error: 'Verschlüsselter Entwurf wiederhergestellt' });
  const recoveredState = state.state;
  const notifications = updates.length;
  assert.equal(state.succeed(oldSuccess), false);
  assert.equal(state.fail(oldFailure, 'APP_LOCKED'), false);
  assert.deepEqual(state.state, recoveredState);
  assert.equal(updates.length, notifications);
  const retry = state.begin();
  assert.equal(state.succeed(retry), true);
  assert.equal(state.state.unsaved, false);
});
