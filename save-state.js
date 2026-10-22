// Track requests, not a single busy flag: older completions must never mark a
// newer edit as saved. Epochs also detach callbacks from a locked/reloaded app.
export function createSaveState(onChange = () => {}) {
  let epoch = 0, revision = 0, savedRevision = 0, errorRevision = 0, error = '';
  const pending = new Set();
  const snapshot = () => Object.freeze({
    unsaved: revision > savedRevision,
    inProgress: pending.size > 0,
    pending: pending.size,
    error,
  });
  const notify = () => onChange(snapshot());
  const current = ticket => ticket.epoch === epoch && pending.has(ticket);
  return {
    get state() { return snapshot(); },
    begin() {
      const ticket = Object.freeze({ epoch, revision: ++revision });
      pending.add(ticket);
      notify();
      return ticket;
    },
    succeed(ticket) {
      if (!current(ticket)) return false;
      pending.delete(ticket);
      savedRevision = Math.max(savedRevision, ticket.revision);
      if (savedRevision >= errorRevision) { error = ''; errorRevision = 0; }
      notify();
      return revision === savedRevision && pending.size === 0;
    },
    fail(ticket, failure) {
      if (!current(ticket)) return false;
      pending.delete(ticket);
      if (ticket.revision > savedRevision && ticket.revision >= errorRevision) {
        error = String(failure);
        errorRevision = ticket.revision;
      }
      notify();
      return false;
    },
    reset({ unsaved = false, error: restoredError = '' } = {}) {
      epoch++;
      pending.clear();
      revision = unsaved ? 1 : 0;
      savedRevision = 0;
      errorRevision = revision;
      error = unsaved ? restoredError : '';
      notify();
    },
  };
}
