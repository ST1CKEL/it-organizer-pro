// Describe the exact local server selected by the existing import rules.
export function serverContents(server) {
  const notes = server?.notes || [];
  return {
    notes: notes.length,
    archivedNotes: notes.filter(note => note.archived).length,
    repositories: (server?.repositories || []).length,
    attachments: notes.reduce((count, note) => count + (note.attachments || []).length, 0),
    history: (server?.history || []).length,
  };
}

export function serverReplacementImpact(data, incoming, matchName = false) {
  if (!incoming || typeof incoming.id !== 'string' || !incoming.id) return null;
  const existing = data.servers.find(server => server.id === incoming.id
    || (matchName && typeof incoming.name === 'string' && server.name === incoming.name));
  return existing ? { id: existing.id, name: existing.name, ...serverContents(existing) } : null;
}
