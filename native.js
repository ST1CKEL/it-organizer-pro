export const isDesktop=Boolean(window.__TAURI__?.core?.invoke);
let unlocked=false,catalogToken=null,catalogGeneration=0;
export const isUnlocked=()=>unlocked;
export const setUnlocked=value=>{unlocked=value;if(!value)catalogGeneration++;};
export async function invoke(command,args={}){
 const generation=catalogGeneration;
 try{if(!isDesktop)throw new Error('IT-Organizer Pro wird als Desktop-App geöffnet.');return await window.__TAURI__.core.invoke(command,args);}
 catch(error){if(String(error).includes('APP_LOCKED')&&generation===catalogGeneration){setUnlocked(false);window.dispatchEvent(new Event('organizer-locked'));}throw error;}
}
let pending=Promise.resolve();
export const appInfo=()=>invoke('app_info');
const changedSession=()=>new Error('APP_LOCKED: Die Sitzung wurde beendet oder der Arbeitsbereich neu geladen.');
export async function loadCatalog(){
 const generation=++catalogGeneration;catalogToken=null;
 const session=await invoke('catalog_session');
 if(generation!==catalogGeneration||!unlocked)throw changedSession();
 catalogToken=session.token;
 const text=await invoke('load_catalog');
 if(generation!==catalogGeneration||!unlocked)throw changedSession();
 return text;
}
export function saveCatalog(data){
 const json=JSON.stringify(data),generation=catalogGeneration,token=catalogToken;
 const current=()=>unlocked&&token!==null&&token===catalogToken&&generation===catalogGeneration;
 const operation=pending.catch(()=>{}).then(async()=>{
  // A queued snapshot may outlive a lock, restore or reload. It must never be
  // submitted to a later session, even when that session is already unlocked.
  if(!current())throw changedSession();
  await invoke('save_catalog',{json});
  if(!current())throw changedSession();
 });
 pending=operation;return operation;
}
export const pickTextFile=kind=>invoke('pick_text_file',{kind});
export const exportCatalog=data=>invoke('export_catalog',{json:JSON.stringify({...data,servers:data.servers.map(server=>({...server,notes:server.notes.map(({attachments,...note})=>note)}))})});
export const copyText=text=>invoke('copy_text',{text});
export const listenAgentChanges=callback=>isDesktop?window.__TAURI__.event.listen('agent-state-changed',callback):Promise.resolve(()=>{});

export const listenNative=(event,callback)=>isDesktop?window.__TAURI__.event.listen(event,callback):Promise.resolve(()=>{});

export function stageCatalogDraft(data){
 // Capture JSON and the old session capability before clearing the renderer.
 const json=JSON.stringify(data),token=catalogToken;clearCatalogSession();
 if(!token)return Promise.reject(new Error('Die Sitzung zum Sichern des Entwurfs fehlt.'));
 return invoke('stage_catalog_draft',{json,token});
}
export const clearCatalogSession=()=>{catalogToken=null;catalogGeneration++;};
