import {validReminder,validTemplate} from './workflows.js';
export const uid = () => crypto.randomUUID();
export const today = () => new Intl.DateTimeFormat('de-DE').format(new Date());
export const initialData = () => ({
  version: 1,
  keys: [
    { id: 'key-apps', name: 'deploy-apps-2026', fingerprint: 'SHA256:demo-apps-n8pQ7', type: 'Ed25519', purpose: 'Deployment interner Anwendungen', created: '18.10.2026' },
    { id: 'key-admin', name: 'homelab-admin', fingerprint: 'SHA256:demo-admin-k2Vx9', type: 'Ed25519', purpose: 'Administration im Homelab', created: '12.10.2026' },
    { id: 'key-mail', name: 'mail-production', fingerprint: 'SHA256:demo-mail-r4Lc2', type: 'Ed25519', purpose: 'Wartung des Mailservers', created: '15.10.2026' },
    { id: 'key-backup', name: 'backup-readonly', fingerprint: 'SHA256:demo-backup-b7Fm4', type: 'Ed25519', purpose: 'Lesender Zugriff auf Sicherungen', created: '16.10.2026' },
    { id: 'key-old', name: 'legacy-migration', fingerprint: 'SHA256:demo-legacy-z9Jt1', type: 'RSA', purpose: 'Zuordnung noch offen', created: '01.10.2026' }
  ],
  servers: [
    { id: 'srv-apps', name: 'apps-01', host: '192.0.2.20', port: 22, user: 'deploy', protocol: 'SSH', project: 'Projekte', environment: 'Produktion', os: 'Debian 13', role: 'Containerhost', purpose: 'Containerhost für interne Anwendungen', services: ['Docker', 'Nextcloud', 'Traefik'], network: 'Internes VPN erforderlich', keyId: 'key-apps', evidence: 'documented', source: 'Beispieldaten · SSH-Inventur', notes: [{ id: 'note-apps', title: 'Anwendungen und Betrieb', text: 'Nextcloud und interne Anwendungen laufen als Docker-Container. Traefik übernimmt den Reverse Proxy. Vor Wartungsarbeiten das interne VPN verbinden.', source: 'Beispiel einer Betriebsnotiz', date: '20.10.2026' }], history: [{ text: 'Beispielzuordnung für deploy-apps-2026 dokumentiert', date: '20.10.2026' }] },
    { id: 'srv-proxmox', name: 'proxmox-01', host: '192.0.2.10', port: 22, user: 'admin', protocol: 'SSH', project: 'Homelab', environment: 'Infrastruktur', os: 'Proxmox VE', role: 'Virtualisierung', purpose: 'Virtuelle Maschinen und Container im Homelab', services: ['Proxmox', 'LXC'], network: 'Lokales Netzwerk', keyId: 'key-admin', evidence: 'documented', source: 'Beispieldaten · manuell erfasst', notes: [], history: [{ text: 'Server als Beispieldatensatz angelegt', date: '18.10.2026' }] },
    { id: 'srv-mail', name: 'mail-01', host: '192.0.2.30', port: 22, user: 'admin', protocol: 'SSH', project: 'Projekte', environment: 'Produktion', os: 'Debian 12', role: 'Mailserver', purpose: 'Mailzustellung und Postfächer', services: ['Postfix', 'Dovecot'], network: 'Internes VPN erforderlich', keyId: 'key-mail', evidence: 'documented', source: 'Beispieldaten · manuell erfasst', notes: [], history: [] },
    { id: 'srv-backup', name: 'backup-01', host: '192.0.2.40', port: 22, user: 'backup', protocol: 'SSH', project: 'Homelab', environment: 'Infrastruktur', os: 'Ubuntu 24.04 LTS', role: 'Sicherungsserver', purpose: 'Versionierte Sicherungen des Homelabs', services: ['Restic', 'SFTP'], network: 'Lokales Netzwerk', keyId: 'key-backup', evidence: 'documented', source: 'Beispieldaten · manuell erfasst', notes: [], history: [] },
    { id: 'srv-win', name: 'win-admin', host: '192.0.2.50', port: 3389, user: 'administrator', protocol: 'RDP', project: 'Homelab', environment: 'Test', os: 'Windows 11', role: 'Administration', purpose: 'Windows-Testumgebung und Administration', services: ['RDP'], network: 'Lokales Netzwerk', keyId: '', evidence: 'suggested', source: 'Beispieldaten · noch zu dokumentieren', notes: [], history: [] }
  ]
});
const serverNameOrder = new Intl.Collator('de', { numeric: true, sensitivity: 'base' });
export function searchServers(data, query = '', project = '', filters = {}) {
  const terms = query.toLocaleLowerCase('de').trim().split(/\s+/).filter(Boolean);
  const keys = new Map(data.keys.map(key => [key.id, key]));
  return data.servers.filter(s => {
    if(filters.archive!=='all' && Boolean(s.archived)!==(filters.archive==='archived'))return false;
    if ((project && s.project !== project) || (filters.environment && s.environment !== filters.environment) ||
        (filters.protocol && s.protocol !== filters.protocol) || (filters.favoritesOnly && !s.favorite)) return false;
    if (!terms.length) return true;
    const relatedKeys = serverKeyIds(s).map(id => keys.get(id)).filter(Boolean);
    const text = [s.name, s.host, s.user, s.port, s.project, s.environment, s.protocol, s.role, s.purpose,
      s.os, s.network, ...s.services, ...(s.repositories || []).flatMap(r => [r.name, r.remote, r.path, r.branch, r.account, r.notes]),
      ...s.notes.flatMap(n => [n.title, n.text, n.source]), ...relatedKeys.flatMap(k => [k.name, k.fingerprint, k.purpose])
    ].join(' ').toLocaleLowerCase('de');
    return terms.every(term => text.includes(term));
  }).sort((a, b) => Number(Boolean(b.favorite)) - Number(Boolean(a.favorite)) || serverNameOrder.compare(a.name, b.name) || a.id.localeCompare(b.id));
}
export function issues(data) {
  return [...data.servers.filter(s => !s.archived && s.evidence === 'suggested').map(s => ({ kind: 'server', id: s.id, title: `${s.name}: Zugang dokumentieren`, text: 'Die Angaben sind vorgeschlagen. Prüfe Konto, Ziel und Zugangsart.' })), ...data.keys.filter(k => !k.archived && !data.servers.some(s => serverKeyIds(s).includes(k.id))).map(k => ({ kind: 'key', id: k.id, title: `${k.name}: Verwendung zuordnen`, text: 'Für diesen Schlüssel ist noch kein Server dokumentiert.' }))];
}
// Parse only literal host blocks; never execute SSH directives or resolve Includes.
export function parseSSH(text) {
  const rows = [], warnings = [], hosts = new Map(); let current = [];
  for (const [index, raw] of text.split(/\r?\n/).entries()) {
    const line = raw.trim(); if (!line || line.startsWith('#')) continue;
    const match = line.match(/^([^\s=]+)(?:\s*=\s*|\s+)(.*)$/);
    if (!match) { warnings.push(`Zeile ${index + 1}: nicht lesbar`); continue; }
    const directive = match[1].toLowerCase();
    const value = match[2].replace(/\s+#.*$/, '').trim().replace(/^"(.*)"$/, '$1');
    if (directive === 'host') {
      current = [];
      for (const name of value.split(/\s+/)) {
        if (/[?*!]/.test(name)) { warnings.push(`Host „${name}“: Muster nicht aufgelöst`); continue; }
        let row = hosts.get(name);
        if (!row) {
          row = { name, host: name, user: '', port: 22, identity: '', protocol: 'SSH' };
          hosts.set(name, row); rows.push(row);
        }
        if (!current.includes(row)) current.push(row);
      }
    } else if (directive === 'match') { current = []; warnings.push(`Zeile ${index + 1}: Match-Block nicht ausgewertet`); }
    else if (['include', 'proxycommand', 'localcommand', 'remotecommand', 'proxyjump'].includes(directive)) { warnings.push(`Zeile ${index + 1}: ${match[1]} nicht ausgeführt oder aufgelöst`); }
    else if (['hostname', 'user', 'port', 'identityfile'].includes(directive)) {
      const field = { hostname: 'host', user: 'user', port: 'port', identityfile: 'identity' }[directive];
      if (directive === 'port' && (!/^\d+$/.test(value) || Number(value) < 1 || Number(value) > 65535)) { warnings.push(`Zeile ${index + 1}: ungültiger Port`); continue; }
      for (const row of current) { row._seen ??= new Set(); if (!row._seen.has(field)) { row[field] = directive === 'port' ? Number(value) : value; row._seen.add(field); } }
    }
  }
  return { rows: rows.map(({ _seen, ...row }) => row), warnings };
}
export function importRows(data, rows) {
  let added = 0, skipped = 0;
  for (const row of rows) {
    if (data.servers.some(s => s.name === row.name || (s.host === row.host && s.user === row.user && s.port === row.port))) { skipped++; continue; }
    data.servers.push({ id: uid(), name: row.name, host: row.host, user: row.user, port: row.port, protocol: 'SSH', project: 'Importiert', environment: 'Unbekannt', os: '', role: '', purpose: '', network: '', keyId: '', services: [], evidence: 'suggested', source: 'SSH-Konfiguration · Import', notes: row.identity ? [{ id: uid(), title: 'Schlüsselpfad aus Import', text: `IdentityFile: ${row.identity}. Der Pfad ist keine bestätigte Schlüsselzuordnung.`, source: 'SSH-Konfiguration', date: today() }] : [], history: [{ text: 'Aus SSH-Konfiguration importiert', date: today() }] }); added++;
  }
  return { added, skipped };
}
export function validData(data) {
  if (!data || data.version !== 1 || !Array.isArray(data.servers) || !Array.isArray(data.keys) || data.servers.length > 10000 || data.keys.length > 10000) return false;
  const stringFields = (obj, fields) => fields.every(f => typeof obj[f] === 'string' && obj[f].length < 100000);
  const ids = new Set();
  for (const k of data.keys) { if(k?.archived!==undefined&&typeof k.archived!=='boolean')return false; if (k?.publicKey!==undefined&&typeof k.publicKey!=='string')return false; if (!k || !stringFields(k, ['id', 'name', 'fingerprint', 'type', 'purpose', 'created']) || !k.id || ids.has(k.id)) return false; ids.add(k.id); }
  if(data.templates!==undefined&&(!Array.isArray(data.templates)||data.templates.length>500||!data.templates.every(validTemplate)||new Set(data.templates.map(t=>t.id)).size!==data.templates.length))return false;
  const serverIds = new Set();
  for (const s of data.servers) {
    if(s?.archived!==undefined&&typeof s.archived!=='boolean')return false;
    if(s?.owner!==undefined&&(typeof s.owner!=='string'||s.owner.length>200))return false;
    if(s?.reminders!==undefined&&(!Array.isArray(s.reminders)||s.reminders.length>100||!s.reminders.every(validReminder)||new Set(s.reminders.map(r=>r.id)).size!==s.reminders.length))return false;
    if (s?.favorite !== undefined && typeof s.favorite !== 'boolean') return false;
    if (!s || !stringFields(s, ['id', 'name', 'host', 'user', 'protocol', 'project', 'environment', 'os', 'role', 'purpose', 'network', 'keyId', 'evidence', 'source']) || !s.id || serverIds.has(s.id) || !['SSH','RDP','HTTPS'].includes(s.protocol) || !['documented','suggested'].includes(s.evidence) || !Number.isInteger(s.port) || s.port < 1 || s.port > 65535 || (s.keyId && !ids.has(s.keyId))) return false;
    if (s.repositories!==undefined&&(!Array.isArray(s.repositories)||s.repositories.some(r=>!r||!['id','name','remote','path','branch','keyId','account','notes'].every(f=>typeof r[f]==='string')||(r.keyId&&!ids.has(r.keyId)))))return false;
    if (!Array.isArray(s.services) || !s.services.every(v => typeof v === 'string') || !Array.isArray(s.notes) || !s.notes.every(n => n && (n.attachments===undefined||(Array.isArray(n.attachments)&&n.attachments.length<=100&&n.attachments.every(a=>a&&typeof a.id==='string'&&typeof a.name==='string'&&Number.isSafeInteger(a.size)&&a.size>=0))) && (n.archived===undefined||typeof n.archived==='boolean') && stringFields(n, ['id', 'title', 'text', 'source', 'date'])) || !Array.isArray(s.history) || !s.history.every(h => h && stringFields(h, ['text', 'date']))) return false;
    serverIds.add(s.id);
  }
  return true;
}
export const serverKeyIds = server => [...new Set([server.keyId,...(server.repositories||[]).map(r=>r.keyId)].filter(Boolean))];
export const keyContexts = (server,keyId) => [...(server.keyId===keyId?[`${server.protocol} · ${server.user||'Konto offen'}`]:[]),...(server.repositories||[]).filter(r=>r.keyId===keyId).map(r=>`Git: ${r.name} · ${r.account||'Konto offen'}`)];

export const emptyData = () => ({version:1,servers:[],keys:[]});
export function validatePassphrase(value) {
  const count=Array.from(String(value)).length;
  return count>=12&&count<=1024&&new TextEncoder().encode(String(value)).length<=4096;
}
export function keyUsage(data,keyId) {
  return data.servers.flatMap(s=>[
    ...(s.keyId===keyId?[{serverId:s.id,server:s.name,kind:'server',id:s.id,label:`${s.name} · ${s.protocol} · ${s.user||'Konto offen'}`}]:[]),
    ...(s.repositories||[]).filter(r=>r.keyId===keyId).map(r=>({serverId:s.id,server:s.name,kind:'repository',id:r.id,label:`${s.name} · Git: ${r.name}`}))
  ]);
}
