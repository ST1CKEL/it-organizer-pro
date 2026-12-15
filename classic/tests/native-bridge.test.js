import test from 'node:test';
import assert from 'node:assert/strict';

test('queued save rejected by a lock preserves a synchronously captured draft using the preceding session capability',async()=>{
 const events=new EventTarget();let locked=false,staged=null;
 globalThis.window={__TAURI__:{core:{invoke:async(command,args)=>{
  if(command==='catalog_session')return {token:'opaque-last-session-token'};
  if(command==='load_catalog')return JSON.stringify({version:1,servers:[],keys:[]});
  if(command==='save_catalog'){if(locked)throw new Error('APP_LOCKED');return;}
  if(command==='stage_catalog_draft'){staged={...args};return;}
  throw new Error(`Unexpected command ${command}`);
 }}},dispatchEvent:event=>events.dispatchEvent(event)};
 const native=await import(`../native.js?draft-race=${Date.now()}`);
 native.setUnlocked(true);await native.loadCatalog();
 const data={version:1,servers:[{name:'last edit'}],keys:[]};
 const saving=native.saveCatalog(data);locked=true;
 const staging=native.stageCatalogDraft(data);
 native.setUnlocked(false);
 data.servers=[];
 await assert.rejects(saving,/APP_LOCKED/);await staging;
 assert.equal(staged.token,'opaque-last-session-token');
 assert.equal(JSON.parse(staged.json).servers[0].name,'last edit');
 assert.equal(native.isUnlocked(),false);
 await assert.rejects(native.stageCatalogDraft(data),/Sitzung/);
 delete globalThis.window;
});

test('a locked save queue cannot write stale snapshots or deliver a stale lock into a replacement session',async()=>{
 let session='old-session',rejectFirst;
 const calls=[];
 globalThis.window={__TAURI__:{core:{invoke:async(command,args)=>{
  if(command==='catalog_session')return {token:session};
  if(command==='load_catalog')return '{}';
  if(command==='save_catalog'){
   calls.push(JSON.parse(args.json));
   if(calls.length===1)await new Promise((_,reject)=>{rejectFirst=reject;});
   return;
  }
  throw new Error(`Unexpected command ${command}`);
 }}},dispatchEvent:()=>{}};
 const native=await import(`../native.js?queue-session=${Date.now()}`);
 native.setUnlocked(true);await native.loadCatalog();
 const first=native.saveCatalog({name:'first old edit'});
 const second=native.saveCatalog({name:'latest old edit'});
 const firstRejected=assert.rejects(first,/APP_LOCKED/);
 const secondRejected=assert.rejects(second,/APP_LOCKED/);
 while(!rejectFirst)await Promise.resolve();
 native.setUnlocked(false);native.clearCatalogSession();
 session='replacement-session';native.setUnlocked(true);await native.loadCatalog();
 const replacement=native.saveCatalog({name:'replacement catalog'});
 rejectFirst(new Error('APP_LOCKED'));
 await Promise.all([firstRejected,secondRejected,replacement]);
 assert.deepEqual(calls,[{name:'first old edit'},{name:'replacement catalog'}]);
 assert.equal(native.isUnlocked(),true);
 delete globalThis.window;
});

test('save queue captures each revision synchronously and continues after a disk error',async()=>{
 const calls=[];let fail=true;
 globalThis.window={__TAURI__:{core:{invoke:async(command,args)=>{
  if(command==='catalog_session')return {token:'active-session'};
  if(command==='load_catalog')return '{}';
  if(command==='save_catalog'){
   calls.push(JSON.parse(args.json));
   if(fail){fail=false;throw new Error('Datenträger voll');}
   return;
  }
  throw new Error(`Unexpected command ${command}`);
 }}},dispatchEvent:()=>{}};
 const native=await import(`../native.js?queue-retry=${Date.now()}`);
 native.setUnlocked(true);await native.loadCatalog();
 const data={name:'first edit'};
 const first=native.saveCatalog(data);
 data.name='second edit';
 const second=native.saveCatalog(data);
 data.name='later unsent edit';
 await assert.rejects(first,/Datenträger voll/);
 await second;
 assert.deepEqual(calls,[{name:'first edit'},{name:'second edit'}]);
 delete globalThis.window;
});

test('a delayed catalog load cannot install a capability from a locked session',async()=>{
 let resolveSession;
 const calls=[];
 globalThis.window={__TAURI__:{core:{invoke:async(command)=>{
  calls.push(command);
  if(command==='catalog_session')return new Promise(resolve=>{resolveSession=resolve;});
  throw new Error(`Unexpected command ${command}`);
 }}},dispatchEvent:()=>{}};
 const native=await import(`../native.js?load-lock=${Date.now()}`);
 native.setUnlocked(true);
 const loading=native.loadCatalog();
 native.setUnlocked(false);native.clearCatalogSession();
 resolveSession({token:'expired-capability'});
 await assert.rejects(loading,/APP_LOCKED/);
 await assert.rejects(native.saveCatalog({name:'stale data'}),/APP_LOCKED/);
 await assert.rejects(native.stageCatalogDraft({name:'stale draft'}),/Sitzung/);
 assert.deepEqual(calls,['catalog_session']);
 delete globalThis.window;
});
