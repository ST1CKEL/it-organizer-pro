import {invoke,setUnlocked} from './native.js';
import {validatePassphrase} from './model.js';
const escape=s=>String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const passwordField=(label,name,autocomplete='new-password')=>`<label class="field">${label}<input name="${name}" type="password" required autocomplete="${autocomplete}"></label>`;
const passphraseHint='<p class="form-hint">12 bis 1.024 Zeichen. Bewahre die Passphrase getrennt von deinen Sicherungen auf. Sie kann nicht zurückgesetzt werden.</p>';
export async function ensureMaster({recovery=false,signal,onUnlocking=()=>{},message=''}={}){
 const checkCurrent=()=>signal?.throwIfAborted();
 const call=async(command,args)=>{checkCurrent();const result=await invoke(command,args);checkCurrent();return result;};
 let status=await call('master_status');
 if(status.unlocked&&!recovery){setUnlocked(true);return null;}
 setUnlocked(false);
 const app=document.querySelector('#app');
 return new Promise((resolve,reject)=>{
  const aborted=()=>reject(signal.reason);
  signal?.addEventListener('abort',aborted,{once:true});
  const finish=value=>{checkCurrent();signal?.removeEventListener('abort',aborted);resolve(value);};
  let preview=null,choice='empty';
  const shell=(body)=>{checkCurrent();app.innerHTML=`<main class="lock-screen"><section class="lock-panel"><div class="lock-brand"><img src="assets/stickelbroeck-mark.png" alt=""><div><strong>Stickelbroeck <span>Labs</span></strong><small>IT-Organizer Pro</small></div></div>${body}<p id="master-error" role="alert" aria-live="polite">${escape(message)}</p></section></main>`;message='';};
  const run=(form,fn)=>{form.onsubmit=async ev=>{ev.preventDefault();if(signal?.aborted)return;const controls=[...form.querySelectorAll('button')];controls.forEach(b=>b.disabled=true);try{await fn(new FormData(form));}catch(error){if(!signal?.aborted&&form.isConnected){document.querySelector('#master-error').textContent=String(error);form.querySelectorAll('[type="password"]').forEach(i=>i.value='');}}finally{controls.forEach(b=>b.disabled=false);}};};
  const discard=async()=>{if(preview){await call('discard_full_backup',{id:preview.id}).catch(()=>{});checkCurrent();preview=null;}};
  const showRestore=()=>{
   shell(`<h1>Sicherung öffnen</h1><p>Stelle den Arbeitsbereich aus einer verschlüsselten .itbackup-Datei wieder her. Die Vorschau verändert deine vorhandenen Daten nicht.</p><form id="recovery-form">${passwordField('Sicherungs-Passphrase','passphrase','off')}<button class="button primary" type="submit">Sicherungsdatei wählen</button><button class="button" id="back-to-unlock" type="button">Zurück zum Entsperren</button></form>`);
   document.querySelector('#back-to-unlock').onclick=async()=>{await discard();showUnlock();};
   run(document.querySelector('#recovery-form'),async f=>{const passphrase=String(f.get('passphrase'));document.querySelector('[name="passphrase"]').value='';preview=await call('preview_full_backup',{passphrase});if(preview)showRestorePreview();});
  };
  const showRestorePreview=()=>{
   const p=preview;
   shell(`<h1>Sicherung wiederherstellen</h1><p>Vom ${escape(new Date(p.created*1000).toLocaleString('de-DE'))} · Version ${escape(p.version)}</p><dl class="recovery-summary"><div><dt>Server</dt><dd>${Number(p.servers)}</dd></div><div><dt>Schlüssel</dt><dd>${Number(p.keys)}</dd></div><div><dt>Private Schlüssel</dt><dd>${Number(p.privateKeys)}</dd></div></dl><p>Der aktuelle Datenbestand wird ersetzt. Eine verschlüsselte Rückfallkopie bleibt erhalten. Die Vorschau läuft nach fünf Minuten ab.</p><form id="recovery-confirm">${passwordField('Neue Master-Passphrase','password')}${passwordField('Passphrase wiederholen','confirm')}${passphraseHint}<label class="confirm-line"><input type="checkbox" name="replace" required> Vorhandenen Arbeitsbereich durch diese Sicherung ersetzen</label><button class="button primary" type="submit">Datenbestand ersetzen</button><button class="button" id="cancel-recovery" type="button">Abbrechen</button></form>`);
   document.querySelector('#cancel-recovery').onclick=async()=>{await discard();showUnlock();};
   run(document.querySelector('#recovery-confirm'),async f=>{const newMaster=String(f.get('password'));if(!validatePassphrase(newMaster))throw new Error('Die neue Passphrase muss 12 bis 1.024 Zeichen enthalten.');if(newMaster!==f.get('confirm'))throw new Error('Die Passphrasen stimmen nicht überein.');document.querySelectorAll('[type="password"]').forEach(i=>i.value='');await call('restore_full_backup',{id:p.id,newMaster});preview=null;status=await call('master_status');showUnlock();});
  };
  const showUnlock=()=>{
   const setup=!status.exists;
   shell(`<h1>${setup?'Arbeitsbereich einrichten':'App entsperren'}</h1><p>${setup?'Server, Dokumentation und Schlüssel werden auf diesem Gerät verschlüsselt gespeichert.':'Entsperre deinen verschlüsselten Arbeitsbereich mit der Master-Passphrase.'}</p>${setup&&status.existingVault?'<p>Verwende die bisherige Passphrase des vorhandenen Tresors.</p>':''}<form id="master-form">${setup&&!status.existingVault?`<fieldset class="start-options"><legend>Beginnen mit</legend><label><input type="radio" name="start" value="empty" checked><span><strong>Leer beginnen</strong><small>Eigene Server und Schlüssel hinzufügen</small></span></label><label><input type="radio" name="start" value="demo"><span><strong>Demo ansehen</strong><small>Beispieldaten ohne echte Zugänge</small></span></label></fieldset>`:''}${passwordField('Master-Passphrase','passphrase',setup?'new-password':'current-password')}${setup?passwordField('Passphrase wiederholen','confirm')+passphraseHint:''}<button class="button primary" type="submit">${setup?'Arbeitsbereich anlegen':'Entsperren'}</button></form><button class="button" id="recover-workspace">Sicherung wiederherstellen</button><p class="lock-footnote">Die automatische Sperre lässt sich in den Sicherheitseinstellungen anpassen. Eine Sicherung kann auch bei beschädigtem Arbeitsbereich eingespielt werden.</p>`);
   document.querySelector('#recover-workspace').onclick=showRestore;
   run(document.querySelector('#master-form'),async f=>{
    const passphrase=String(f.get('passphrase'));if(setup&&!status.existingVault&&!validatePassphrase(passphrase))throw new Error('Die Passphrase muss 12 bis 1.024 Zeichen enthalten.');if(setup&&passphrase!==f.get('confirm'))throw new Error('Die Passphrasen stimmen nicht überein.');
    choice=String(f.get('start')||'empty');onUnlocking(true);
    try{await call('master_unlock',{passphrase,create:setup});document.querySelectorAll('input').forEach(i=>i.value='');setUnlocked(true);finish(setup?choice:null);}finally{onUnlocking(false);}
   });
   document.querySelector('[name="passphrase"]').focus();
  };
  if(recovery)showRestore();else showUnlock();
 });
}
export async function lockApplication(){await invoke('master_lock');setUnlocked(false);window.dispatchEvent(new Event('organizer-locked'));}
