import test from 'node:test';
import assert from 'node:assert/strict';
import {initialData} from './fixtures/catalog.js';import {searchServers,issues,parseSSH,importRows,validData} from '../model.js';
test('seed is valid and relations remain intact after renaming', () => {
  const data = initialData(); assert.ok(validData(data));
  const key = data.keys[0]; key.name = 'renamed-key'; data.servers[0].name = 'renamed-host';
  assert.equal(searchServers(data, 'renamed-key')[0].id, data.servers[0].id);
  assert.equal(searchServers(data, key.fingerprint).length, 1);
  assert.equal(data.servers[0].keyId, key.id);
});
test('search includes notes, supports combined terms and collection filters', () => {
  const data = initialData(); assert.equal(searchServers(data, 'apps VPN').length, 1);
  assert.equal(searchServers(data, 'Traefik', 'Homelab').length, 0);
  assert.equal(searchServers(data, 'Traefik', 'Projekte').length, 1);
  assert.equal(searchServers(data, 'Anwendungen und Betrieb').length, 1);
  assert.equal(searchServers(data, 'Betriebsnotiz').length, 1);
});
test('SSH parser does not evaluate commands, match or wildcards and rejects bad ports', () => {
  const parsed = parseSSH('Host test other\n HostName 192.0.2.99\n User deploy\n Port 2200\n IdentityFile "~/.ssh/test"\n ProxyCommand touch /tmp/never\nHost *\n User root\nHost third\n Port 90000\nMatch exec "touch /tmp/never"\n User unexpected\nInclude ~/.ssh/config.d/*');
  assert.equal(parsed.rows.length, 3); assert.equal(parsed.rows[0].user, 'deploy'); assert.equal(parsed.rows[1].port, 2200);
  assert.equal(parsed.rows[0].identity, '~/.ssh/test'); assert.equal(parsed.rows[2].user, ''); assert.equal(parsed.rows[2].port, 22);
  assert.equal(parsed.warnings.length, 5);
});
test('SSH first-value semantics and equals directives work', () => {
  const parsed = parseSSH('Host one\n HostName=192.0.2.99\n User=deploy\n User root\n Port = 2222');
  assert.equal(parsed.rows[0].host, '192.0.2.99'); assert.equal(parsed.rows[0].user, 'deploy'); assert.equal(parsed.rows[0].port, 2222);
});
test('repeated literal SSH blocks merge fields and retain the first explicit value for each alias', () => {
 const parsed=parseSSH('Host apps apps other\n HostName 192.0.2.99\nHost apps\n User deploy\n Port 2222\nHost apps other\n User admin\n Port 2200\n IdentityFile ~/.ssh/deploy\nHost apps\n HostName ignored.example');
 assert.equal(parsed.rows.length,2);
 assert.deepEqual(parsed.rows.map(r=>[r.name,r.host,r.user,r.port,r.identity]),[
  ['apps','192.0.2.99','deploy',2222,'~/.ssh/deploy'],
  ['other','192.0.2.99','admin',2200,'~/.ssh/deploy']
 ]);
 assert.deepEqual(parsed.warnings,[]);
 const data=initialData();assert.equal(importRows(data,parsed.rows).added,2);
 assert.equal(data.servers.find(s=>s.name==='apps').port,2222);
});
test('reimport is idempotent and ambiguous identity is not associated as a key', () => {
  const data=initialData(); const rows=parseSSH('Host fresh\n HostName 192.0.2.80\n User deploy\n IdentityFile ~/.ssh/deploy-apps-2026').rows;
  assert.deepEqual(importRows(data,rows), {added:1,skipped:0}); assert.deepEqual(importRows(data,rows),{added:0,skipped:1});
  assert.equal(data.servers.at(-1).keyId,''); assert.ok(data.servers.at(-1).notes[0].text.includes('IdentityFile'));
  assert.ok(validData(data)); assert.equal(issues(data).length,3);
});
test('restore rejects broken relations, duplicate IDs, invalid ports and malformed notes', () => {
  for (const mutate of [d=>d.servers[0].keyId='missing',d=>d.servers[0].port=0,d=>d.keys[1].id=d.keys[0].id,d=>d.servers[0].notes.push({}),d=>d.servers[0].evidence='verified']) {
    const data=initialData(); mutate(data); assert.equal(validData(data),false);
  }
});
test('JSON roundtrip preserves all relations and history', () => { const data=initialData(); const restored=JSON.parse(JSON.stringify(data)); assert.ok(validData(restored)); assert.deepEqual(restored,data); });
test('new passphrases count Unicode code points consistently at both boundaries',async()=>{
 const {validatePassphrase}=await import('../model.js');
 assert.equal(validatePassphrase('a'.repeat(11)),false);assert.equal(validatePassphrase('a'.repeat(12)),true);
 assert.equal(validatePassphrase('🔐'.repeat(11)),false);assert.equal(validatePassphrase('🔐'.repeat(12)),true);
 assert.equal(validatePassphrase('🔐'.repeat(1024)),true);assert.equal(validatePassphrase('a'.repeat(1025)),false);
});
test('empty start contains no demo data, archived keys stop creating orphan issues, usage lists include all Git references',async()=>{
 const {emptyData,keyUsage}=await import('../model.js');assert.ok(validData(emptyData()));assert.deepEqual(emptyData().servers,[]);
 const data=initialData();data.keys.find(k=>k.id==='key-old').archived=true;assert.equal(issues(data).length,1);
 data.servers[0].repositories=[{id:'g1',name:'Repo',remote:'git@example.test:a.git',path:'/srv/a',branch:'main',keyId:'key-apps',account:'git',notes:''}];
 assert.deepEqual(keyUsage(data,'key-apps').map(u=>u.kind),['server','repository']);
 data.servers[0].notes[0].archived=true;assert.ok(validData(data));data.servers[0].notes[0].archived='true';assert.equal(validData(data),false);
});
test('attachment metadata validation rejects malformed resource sizes',()=>{
 const data=initialData(),note=data.servers[0].notes[0];note.attachments=[{id:'file-1',name:'runbook.txt',size:123}];assert.ok(validData(data));
 for(const size of [-1,1.5,'123',Infinity]){note.attachments[0].size=size;assert.equal(validData(data),false);}
});
test('fleet filters intersect with search and collections, with favorites naturally sorted first',()=>{
 const data=initialData();
 data.servers.push({...structuredClone(data.servers[0]),id:'srv-apps-10',name:'apps-10'});
 data.servers.push({...structuredClone(data.servers[0]),id:'srv-apps-2',name:'apps-2'});
 data.servers.find(s=>s.id==='srv-mail').favorite=true;
 assert.deepEqual(searchServers(data,'','Projekte').map(s=>s.name),['mail-01','apps-01','apps-2','apps-10']);
 assert.deepEqual(searchServers(data,'','',{environment:'Produktion',protocol:'SSH',favoritesOnly:true}).map(s=>s.id),['srv-mail']);
 assert.equal(searchServers(data,'','Homelab',{favoritesOnly:true}).length,0);
 assert.equal(searchServers(data,'Traefik','',{environment:'Produktion',protocol:'RDP'}).length,0);
 assert.equal(data.servers[0].id,'srv-apps','search must not reorder the stored catalog');
 assert.ok(validData(JSON.parse(JSON.stringify(data))));
 data.servers[0].favorite='true';assert.equal(validData(data),false);
});
test('search covers network, roles, environment, protocol and repository account/branch',()=>{
 const data=initialData();
 assert.deepEqual(searchServers(data,'Produktion SSH VPN Containerhost').map(s=>s.id),['srv-apps']);
 data.servers[0].repositories=[{id:'repo',name:'Config',remote:'git@example.test:a',path:'/srv/a',branch:'release-2026',account:'deployment-bot',notes:'Infrastructure as code',keyId:'key-apps'}];
 assert.deepEqual(searchServers(data,'deployment-bot release-2026 infrastructure').map(s=>s.id),['srv-apps']);
});
