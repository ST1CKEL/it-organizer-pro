import { uid, today, validData } from './model.js';
const copy = value => JSON.parse(JSON.stringify(value));
export function exportItem(data, kind, id) {
  let servers=[], keys=[];
  if(kind==='server') {
    const server=data.servers.find(s=>s.id===id);if(!server)throw new Error('Server nicht gefunden.');
    servers=[copy(server)];servers[0].notes=servers[0].notes.map(({attachments,...note})=>note);
    const ids=new Set([server.keyId,...(server.repositories||[]).map(r=>r.keyId)].filter(Boolean));
    keys=data.keys.filter(k=>ids.has(k.id)).map(copy);
  } else if(kind==='key') {
    const key=data.keys.find(k=>k.id===id);if(!key)throw new Error('Schlüssel nicht gefunden.');keys=[copy(key)];
  } else throw new Error('Unbekannter Exporttyp.');
  return {format:'it-organizer-transfer',version:1,kind,exportedAt:new Date().toISOString(),catalog:{version:1,servers,keys}};
}
export function validateTransfer(bundle) {
  return Boolean(bundle&&bundle.format==='it-organizer-transfer'&&bundle.version===1&&['server','key'].includes(bundle.kind)&&validData(bundle.catalog)&&(bundle.kind==='server'?bundle.catalog.servers.length===1:bundle.catalog.servers.length===0&&bundle.catalog.keys.length===1));
}
export function importItem(data,bundle,mode='skip') {
  if(!validateTransfer(bundle)||!['skip','copy','replace'].includes(mode))throw new Error('Ungültiges Einzelpaket.');
  const incoming=bundle.catalog.servers[0];
  const existing=incoming?data.servers.find(s=>s.id===incoming.id||s.name===incoming.name):null;
  if(existing&&mode==='skip')return {added:0,updated:0,keysAdded:0,skipped:1,serverId:existing.id};
  const map=new Map();let keysAdded=0;
  for(const key of bundle.catalog.keys){
    const found=data.keys.find(k=>k.fingerprint===key.fingerprint);
    if(found){map.set(key.id,found.id);continue;}
    // Foreign IDs must never acquire a local private key by coincidence.
    const entry={...copy(key),id:uid()};data.keys.push(entry);map.set(key.id,entry.id);keysAdded++;
  }
  if(!incoming)return {added:0,updated:0,keysAdded,skipped:keysAdded?0:1,keyId:map.get(bundle.catalog.keys[0].id)};
  const server=copy(incoming);server.keyId=map.get(server.keyId)||'';
  server.repositories=(server.repositories||[]).map(r=>({...r,id:uid(),keyId:map.get(r.keyId)||''}));
  server.notes=server.notes.map(({attachments,...n})=>({...n,id:uid()}));
  server.id=existing&&mode==='replace'?existing.id:uid();
  if(existing&&mode==='copy'){let n=1;let name;do{name=`${incoming.name} (Import ${n++})`;}while(data.servers.some(s=>s.name===name));server.name=name;}
  server.history.push({date:today(),text:mode==='replace'?'Server aus Einzelpaket aktualisiert':'Server aus Einzelpaket importiert'});
  if(existing&&mode==='replace')data.servers[data.servers.indexOf(existing)]=server;else data.servers.push(server);
  return {added:existing&&mode==='replace'?0:1,updated:existing&&mode==='replace'?1:0,keysAdded,skipped:0,serverId:server.id};
}
export function validRepository(repo, keys) {
  if(!repo||!['id','name','remote','path','branch','keyId','account','notes'].every(f=>typeof repo[f]==='string'&&repo[f].length<=4096)||!repo.id||!repo.name.trim()||(!repo.remote&&!repo.path)|| (repo.keyId&&!keys.some(k=>k.id===repo.keyId)))return false;
  if(/[\x00-\x1f\x7f]/.test(repo.remote+repo.path))return false;
  if(repo.path&&!repo.path.startsWith('/'))return false;
  if(repo.remote){
    if((repo.remote.includes('://')&&!repo.remote.startsWith('https://')&&!repo.remote.startsWith('ssh://'))||/[?#]/.test(repo.remote))return false;
    if(repo.remote.startsWith('https://')||repo.remote.startsWith('ssh://')){try{const u=new URL(repo.remote);if(u.password||(!u.hostname)||u.search||u.hash||(u.protocol==='https:'&&u.username))return false;}catch{return false;}}
    else if(!/^(?:[a-zA-Z0-9_.-]+@)?[a-zA-Z0-9.-]+:[^\s]+$/.test(repo.remote))return false;
  }
  return true;
}
