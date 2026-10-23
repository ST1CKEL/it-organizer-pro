import {createProductivity} from './productivity.js';
import { uid, today, searchServers, issues, parseSSH, importRows, validData, serverKeyIds, keyContexts, emptyData } from './model.js';
import {ensureMaster,lockApplication} from './gate.js';
import { createFeatures } from './features.js';
import { createSaveState } from './save-state.js';
import { appInfo, loadCatalog, saveCatalog, pickTextFile, exportCatalog, copyText, invoke, setUnlocked, isUnlocked, listenNative, stageCatalogDraft, clearCatalogSession } from './native.js';
let data, unsaved = false, nativeInfo = {}, saveInProgress = false, saveError = '';
let noteQuery='', showArchivedNotes=false,recoveryRequested=false,workspaceEpoch=0,initialization=null,gateUnlocking=false;
let view = 'servers', project = '', query = '', selected, keySelected, tab = 'overview';
const expandedServers = new Set();
let toolsOpen=false;
let fleetFilters={environment:'',protocol:'',favoritesOnly:false},filtersOpen=false;
const clearFleetFilters=()=>{fleetFilters={environment:'',protocol:'',favoritesOnly:false};};
const hasFleetFilters=()=>Boolean(project||query||fleetFilters.environment||fleetFilters.protocol||fleetFilters.favoritesOnly||fleetFilters.archive);
const serverSections = [['overview','Übersicht','server'],['server-keys','Schlüssel','key'],['access','Zugänge','terminal'],['knowledge','Dokumentation','book'],['git','Git','git'],['agent','KI-Freigabe','shield'],['maintenance','Wartung','bell'],['history','Verlauf','clock']];
const app = document.querySelector('#app'), dialog = document.querySelector('#dialog');
const icons = {
  star:'<path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9Z"/>',
  filter:'<path d="M3 5h18l-7 8v6l-4 2v-8Z"/>',
  rack:'<rect x="3" y="2" width="18" height="20" rx="3"/><path d="M3 9h18M3 16h18M7 5.5h.01M7 12.5h.01M7 19h.01M12 5.5h5M12 12.5h5M12 19h5"/>',
  home:'<path d="m3 10 9-7 9 7v11h-7v-7h-4v7H3Z"/>',
  link:'<path d="m10 14 4-4M8 16l-1 1a4 4 0 0 1-6-6l6-6a4 4 0 0 1 6 0M16 8l1-1a4 4 0 0 1 6 6l-6 6a4 4 0 0 1-6 0" transform="translate(1 0) scale(.9)"/>',
  document:'<path d="M5 2h10l5 5v15H5zM14 2v6h6M9 12h7M9 16h7"/>',
  cube:'<path d="m12 2 9 5v10l-9 5-9-5V7zM3 7l9 5 9-5M12 12v10"/>',
  network:'<circle cx="12" cy="5" r="3"/><circle cx="5" cy="19" r="3"/><circle cx="19" cy="19" r="3"/><path d="M10 8 6 16M14 8l4 8M8 19h8"/>',
  lock:'<rect x="4" y="10" width="16" height="12" rx="2"/><path d="M7 10V6a5 5 0 0 1 10 0v4M12 15v3"/>',
  bell:'<path d="M18 8a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9M10 21h4"/>',
  git:'<circle cx="6" cy="5" r="3"/><circle cx="18" cy="6" r="3"/><circle cx="6" cy="19" r="3"/><path d="M6 8v8M18 9c0 6-12 0-12 7"/>',
  layers: '<path d="m12 3 9 5-9 5-9-5 9-5Zm-9 9 9 5 9-5M3 16l9 5 9-5"/>',
  server: '<rect x="3" y="3" width="18" height="7" rx="2"/><rect x="3" y="14" width="18" height="7" rx="2"/><path d="M7 6.5h.01M7 17.5h.01M11 6.5h6M11 17.5h6"/>',
  key: '<circle cx="8" cy="8" r="5"/><path d="m11.5 11.5 9 9M15 15l3-3M18 18l3-3"/>',
  inbox: '<path d="m4 4-2 10v6h20v-6L20 4H4Z M2 14h6l2 3h4l2-3h6"/>',
  folder: '<path d="M3 5h6l2 3h10v12H3V5Z"/>',
  search: '<circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 5 5"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  arrow: '<path d="M7 17 17 7M7 7h10v10"/>',
  chevron: '<path d="m9 5 7 7-7 7"/>',
  terminal: '<path d="m5 5 6 7-6 7M13 19h6"/>',
  check: '<path d="m5 12 4 4L19 6"/>',
  shield: '<path d="m12 3 8 3v6c0 5-8 9-8 9s-8-4-8-9V6l8-3Z"/><path d="m8 12 3 3 5-6"/>',
  settings: '<path d="M3 7h18M3 17h18"/><circle cx="8" cy="7" r="3"/><circle cx="16" cy="17" r="3"/>',
  download: '<path d="M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5"/>',
  upload: '<path d="M12 16V4m-5 5 5-5 5 5M4 16v5h16v-5"/>',
  clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
  edit: '<path d="m15 4 5 5M4 20l5-1L21 7l-5-5L4 14v6Z"/>',
  spark: '<path d="m12 3 2.5 6.5L21 12l-6.5 2.5L12 21l-2.5-6.5L3 12l6.5-2.5L12 3Z"/>',
  close: '<path d="m6 6 12 12M6 18 18 6"/>',
  copy: '<rect x="8" y="8" width="13" height="13" rx="2"/><path d="M16 8V3H3v13h5"/>',
  book: '<path d="M12 5v16M12 5C8 2 3 3 3 3v16s5-1 9 2c4-3 9-2 9-2V3s-5-1-9 2Z"/>',
  monitor: '<rect x="2" y="3" width="20" height="14" rx="2"/><path d="M8 21h8M12 17v4"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7h.01"/>'
};
const icon = (name, cls = '') => `<svg class="icon ${cls}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${icons[name] || icons.server}</svg>`;
const e = v => String(v ?? '').replace(/[&<>"']/g, c => ({ '&':'&amp;', '<':'&lt;', '>':'&gt;', '"':'&quot;', "'":'&#39;' }[c]));
const badge = (text, kind = '') => `<span class="badge ${kind}">${e(text)}</span>`;
const saveState = createSaveState(state => {
  unsaved=state.unsaved;saveInProgress=state.inProgress;saveError=state.error;
  showSaveError();
});
async function save() {
  if(!data||!isUnlocked())return false;
  const ticket=saveState.begin();
  try { await saveCatalog(data);return saveState.succeed(ticket); }
  catch(error) { return saveState.fail(ticket,error); }
}
function saveStatusText(){return saveInProgress?'Änderungen werden gespeichert …':unsaved?'Ungespeicherte Änderungen':'Auf diesem Gerät gespeichert';}
function showSaveError(){
 const status=document.querySelector('#save-state');if(status){status.textContent=saveStatusText();status.setAttribute('aria-busy',String(saveInProgress));}
 document.querySelector('#save-error')?.remove();
 if(!unsaved||!saveError||!isUnlocked())return;
 const banner=document.createElement('aside');banner.id='save-error';banner.className='persistent-error';banner.setAttribute('role','alert');
 banner.innerHTML=`<div><strong>Änderungen noch nicht auf dem Datenträger gespeichert</strong><p>${e(saveError)} · Erneut speichern oder eine verschlüsselte Sicherung erstellen, sobald das Ziel wieder verfügbar ist. Beende die App erst nach erfolgreichem Speichern.</p></div><button class="button small" data-action="retry-save" ${saveInProgress?'disabled':''}>${saveInProgress?'Speichert …':'Erneut speichern'}</button><button class="button small" data-action="export">Katalog als Datei retten</button>`;
 document.querySelector('.work-area')?.prepend(banner);
}
let toastTimer;
function toast(text) {const el=document.querySelector('#toast');el.textContent=text;el.classList.add('show');clearTimeout(toastTimer);toastTimer=setTimeout(()=>el.classList.remove('show'),4500);}
function navButton(id, name, ico, count) { return `<button class="nav-item ${view === id && !project ? 'active' : ''}" aria-label="${name}" data-view="${id}">${icon(ico)}<span>${name}</span>${count !== undefined ? `<small class="${id === 'issues' ? 'amber' : ''}">${count}</small>` : ''}</button>`; }
const features=createFeatures({e,icon,badge,field:(...a)=>field(...a),select:(...a)=>select(...a),showDialog,toast,save:()=>save(),unsaved:()=>unsaved,reload:()=>initialize(),render:()=>render(),data:()=>data,replaceData:value=>{data=value;},selected:()=>selected,web:()=>Boolean(nativeInfo.web),platform:()=>nativeInfo,importSSH:()=>importDialog(),afterImport:result=>{if(result.serverId){selected=result.serverId;expandedServers.add(selected);view='servers';tab='overview';}else if(result.keyId){keySelected=result.keyId;view='keys';}query='';project='';clearFleetFilters();render();productivity.refresh().then(()=>{if(isUnlocked())render();}).catch(error=>toast(String(error)));}});
const productivity=createProductivity({e,icon,field:(...a)=>field(...a),select:(...a)=>select(...a),showDialog,toast,save,render,data:()=>data,query:()=>query,selected:()=>selected,editServer,setArchive:archived=>{fleetFilters.archive=archived?'archived':'';render();},restorePreview:p=>features.restorePreview(p),externalBackupButton:()=>features.button('restore-backup','Andere Sicherungsdatei öffnen','folder'),externalBackup:()=>features.action('x-restore-backup',{})});
function serverTree(){
  const servers=searchServers(data,query,project,fleetFilters);
  const groups=[...new Set(servers.map(s=>s.project||'Ohne Sammlung'))];
  return groups.map(group=>`<section class="tree-group"><h3>${icon('folder')} ${e(group)}<span>${servers.filter(s=>(s.project||'Ohne Sammlung')===group).length}</span></h3>${servers.filter(s=>(s.project||'Ohne Sammlung')===group).map(s=>{
    const active=view==='servers'&&selected===s.id;
    const expanded=expandedServers.has(s.id);
    return `<div class="tree-node ${active?'current-server':''}"><button class="tree-server ${active?'selected':''}" data-server="${e(s.id)}" aria-expanded="${expanded}" aria-label="${e(s.name)}"><span class="tree-disclosure ${expanded?'expanded':''}">${icon('chevron')}</span>${icon(s.protocol==='RDP'?'monitor':'server')}<span><strong>${e(s.name)}${s.favorite?`<span class="tree-favorite" title="Favorit">${icon('star')}</span>`:''}</strong><small>${e(s.host)}</small></span>${s.evidence==='suggested'?'<i class="needs-review" title="Zu dokumentieren"></i>':''}</button>${expanded?`<nav class="server-submenu" aria-label="Bereiche von ${e(s.name)}">${serverSections.slice(0,5).map(([id,label,ico])=>`<button data-server-section="${e(s.id)}" data-section="${id}" class="tree-section ${active&&tab===id?'active':''}" ${active&&tab===id?'aria-current="page"':''}>${icon(ico)}<span>${label}</span>${id==='knowledge'?`<small>${s.notes.length}</small>`:id==='server-keys'?`<small>${serverKeyIds(s).length}</small>`:''}</button>`).join('')}<details class="server-extras" ${active&&['agent','maintenance','history'].includes(tab)?'open':''}><summary>Weitere Bereiche</summary>${serverSections.slice(5).map(([id,label,ico])=>`<button data-server-section="${e(s.id)}" data-section="${id}" class="tree-section ${active&&tab===id?'active':''}" ${active&&tab===id?'aria-current="page"':''}>${icon(ico)}<span>${label}</span>${id==='knowledge'?`<small>${s.notes.length}</small>`:id==='server-keys'?`<small>${serverKeyIds(s).length}</small>`:''}</button>`).join('')}</details></nav>`:''}</div>`;
  }).join('')}</section>`).join('')||(!data.servers.length?'<div class="tree-empty">Deine Server erscheinen hier.</div>':`<div class="tree-empty">Keine Server gefunden.<br><button class="text-button" data-action="reset-filters">Suche und Filter zurücksetzen</button></div>`);
}
function render() {
  if(!data||!isUnlocked())return;
  const projects=[...new Set(data.servers.map(s=>s.project))].filter(Boolean).sort((a,b)=>a.localeCompare(b,'de'));
  const matches=searchServers(data,query,project,fleetFilters);
  if(view==='servers'&&!matches.some(s=>s.id===selected)){selected=matches[0]?.id;if(selected)expandedServers.add(selected);}
  const activeServer=data.servers.find(s=>s.id===selected);
  app.innerHTML=`<div class="desktop-shell"><aside class="sidebar"><a href="#" class="brand" aria-label="IT-Organizer Pro Startseite"><img class="brand-logo" src="/assets/stickelbroeck-mark.png" alt=""><span class="brand-name"><strong>Stickelbroeck <em>Labs</em></strong><small>IT-Organizer Pro</small></span></a><div class="tree-toolbar"><span>Server <b aria-label="${matches.length} von ${data.servers.length} Servern">${matches.length===data.servers.length?data.servers.length:`${matches.length} / ${data.servers.length}`}</b></span><button class="icon-button" data-action="new-server" aria-label="Server hinzufügen">${icon('plus')}</button></div><label class="collection-filter" ${data.servers.length?'':'hidden'}><select id="collection-filter" aria-label="Server nach Sammlung filtern"><option value="">Alle Sammlungen</option>${projects.map(p=>`<option value="${e(p)}" ${p===project?'selected':''}>${e(p)}</option>`).join('')}</select></label>${data.servers.length?fleetControls():''}<div class="server-tree" aria-label="Serververzeichnis">${serverTree()}</div><div class="sidebar-tools">${navButton('servers','Server','server')}${navButton('credentials','Alle Zugänge','lock')}<details class="workspace-tools" ${toolsOpen||['keys','maintenance','grants','issues'].includes(view)?'open':''}><summary>Weitere Werkzeuge</summary>${navButton('maintenance','Termine','bell',productivity.dueCount())}<button class="nav-item ${view==='grants'?'active':''}" data-view="grants" aria-label="Alle KI-Freigaben">${icon('shield')}<span>KI-Freigaben</span><small>${features.grantCount()}</small></button><button class="nav-item ${view==='issues'?'active':''}" data-view="issues" aria-label="Klärung">${icon('inbox')}<span>Zu klären</span><small>${issues(data).length}</small></button><button class="nav-item ${view==='keys'?'active':''}" data-view="keys" aria-label="Alle Schlüssel">${icon('key')}<span>Alle Schlüssel</span><small>${data.keys.length}</small></button></details><button class="nav-item ${view==='settings'?'active':''}" data-action="settings" aria-label="Einstellungen">${icon('settings')}<span>Einstellungen</span></button>${features.vaultButton()}<div class="sidebar-local">${icon('monitor')}<span>Auf diesem Gerät gespeichert<small>Stickelbroeck Labs</small></span></div></div></aside><div class="work-area"><header class="topbar"><label class="global-search">${icon('search')}<input id="search" type="search" aria-label="Server, Schlüssel und Wissen suchen" placeholder="Im Katalog suchen …" value="${e(query)}"><kbd>Ctrl K</kbd></label><div class="topbar-tools">${window.organizerTheme?.controls()||''}</div><button class="button toolbar-import" data-action="x-import-menu">${icon('upload')} Importieren</button></header><main id="main" data-view="${e(view)}">${nativeInfo.experimental?'<div class="notice" role="status"><div><strong>Experimentelle Vorschau</strong><p>Noch nicht im Alltag auf Windows/macOS geprüft. KI-SSH, Gerätesperren-Erkennung und automatische Updates sind noch nicht verfügbar. Manuelles Sperren und die Inaktivitätssperre sind eingerichtet.</p></div></div>':''}${view==='servers'?serversView():view==='keys'?keysView():view==='issues'?issuesView():view==='grants'?features.grantsView():view==='credentials'?productivity.credentialsView():view==='maintenance'?productivity.maintenanceView():settingsView()}</main><footer class="statusbar"><span>${icon('shield')} <span id="save-state" role="status" aria-live="polite" aria-atomic="true" aria-busy="${saveInProgress}">${saveStatusText()}</span></span><span>${data.servers.length} Server<span class="footer-divider">/</span>${data.keys.length} Schlüssel<span class="footer-divider">/</span>v${e(nativeInfo.version||'—')}</span></footer></div></div>`;
  showSaveError();
  document.querySelector('.workspace-tools')?.addEventListener('toggle',event=>{toolsOpen=event.target.open;});
  for(const name of ['environment','protocol','archive'])document.querySelector(`#fleet-${name}`)?.addEventListener('change',event=>{fleetFilters[name]=event.target.value;view='servers';render();document.querySelector(`#fleet-${name}`)?.focus();});
  document.querySelector('#note-search')?.addEventListener('input',event=>{noteQuery=event.target.value;const pos=event.target.selectionStart;render();const input=document.querySelector('#note-search');input?.focus();input?.setSelectionRange(pos,pos);});
  document.querySelector('#archived-notes')?.addEventListener('change',event=>{showArchivedNotes=event.target.checked;render();});
  document.querySelector('#search').addEventListener('input',event=>{query=event.target.value;const start=event.target.selectionStart,end=event.target.selectionEnd;if(!['servers','keys','credentials'].includes(view))view='servers';render();const input=document.querySelector('#search');input?.focus();if(start!==null)input?.setSelectionRange(start,end);});
  document.querySelector('#collection-filter').addEventListener('change',event=>{project=event.target.value;query='';view='servers';render();document.querySelector('#collection-filter')?.focus();});
}
function fleetControls(){
  const active=Number(Boolean(fleetFilters.environment))+Number(Boolean(fleetFilters.protocol));
  const environments=[...new Set(data.servers.map(s=>s.environment))].filter(Boolean).sort((a,b)=>a.localeCompare(b,'de'));
  return `<div class="fleet-controls"><div class="fleet-buttons"><button data-action="favorites-only" class="fleet-button" aria-pressed="${fleetFilters.favoritesOnly}">${icon('star')} Favoriten</button><button data-action="toggle-filters" class="fleet-button" aria-expanded="${filtersOpen}" aria-controls="fleet-filters">${icon('filter')} Filter${active?` (${active})`:''}</button></div><div id="fleet-filters" class="fleet-filter-fields" ${filtersOpen?'':'hidden'}><label>Umgebung<select id="fleet-environment"><option value="">Alle Umgebungen</option>${environments.map(value=>`<option value="${e(value)}" ${fleetFilters.environment===value?'selected':''}>${e(value)}</option>`).join('')}</select></label><label>Bestand<select id="fleet-archive"><option value="">Aktive Server</option><option value="archived" ${fleetFilters.archive==='archived'?'selected':''}>Archivierte Server</option><option value="all" ${fleetFilters.archive==='all'?'selected':''}>Alle Server</option></select></label><label>Zugangsart<select id="fleet-protocol"><option value="">Alle Zugangsarten</option>${['SSH','RDP','HTTPS'].map(value=>`<option ${fleetFilters.protocol===value?'selected':''}>${value}</option>`).join('')}</select></label>${hasFleetFilters()?'<button class="text-button" data-action="reset-filters">Suche und Filter zurücksetzen</button>':''}</div></div>`;
}
function serversView(){
  const s=data.servers.find(s=>s.id===selected),filtered=hasFleetFilters();
  return s?`<section class="server-detail workspace-sheet" data-section="${e(tab)}">${detail(s)}</section>`:`<div class="empty welcome-empty"><span class="empty-icon">${icon(filtered?'search':'server')}</span><h2>${filtered?'Keine passenden Server':'Dein erster Server'}</h2><p>${filtered?'Für diese Kombination aus Suche, Sammlung und Filtern gibt es keine Treffer.':'Füge einen Server hinzu. Schlüssel, Zugänge und Dokumentation ordnest du ihm anschließend zu.'}</p>${filtered?'<button class="button" data-action="reset-filters">Suche und Filter zurücksetzen</button>':`<button class="button primary" data-action="new-server">${icon('plus')} Server hinzufügen</button><button class="text-button welcome-import" data-action="x-import-menu">Vorhandene Einträge importieren</button>`}</div>`;
}
function detail(s){
  const key=data.keys.find(k=>k.id===s.keyId);
  const section=serverSections.find(([id])=>id===tab)||serverSections[0];
  return `<div class="detail-heading"><div class="breadcrumb">${icon('home')}${icon('chevron')}${e(s.project)}${icon('chevron')}${e(s.name)}${icon('chevron')}<strong>${section[1]}</strong></div><div class="detail-title"><div class="server-identity"><div><div class="server-name-line"><h2>${e(s.name)}</h2><button class="icon-button favorite-toggle" data-action="toggle-favorite" aria-label="${s.favorite?'Aus Favoriten entfernen':'Als Favorit markieren'}" title="${s.favorite?'Aus Favoriten entfernen':'Als Favorit markieren'}" aria-pressed="${Boolean(s.favorite)}">${icon('star')}</button></div><p>${e(s.purpose||'Zweck noch nicht dokumentiert')}</p></div></div><div class="actions"><details class="server-actions"><summary class="button">Mehr</summary><div>${productivity.button('manage','Verwalten','layers')}${features.button('export-server','Server exportieren','download')}</div></details><button class="button" data-action="edit-server" aria-label="Server bearbeiten">${icon('edit')} Bearbeiten</button><button class="button primary" data-action="connection">${icon('terminal')} Verbindungsdetails</button></div></div><div class="detail-badges">${s.archived?badge('Archiviert','warning'):''}<code>${e(s.host)}</code><span class="metadata-divider"></span>${badge(s.environment,s.environment==='Produktion'?'production':'')}${badge(s.protocol)}${badge(s.evidence==='suggested'?'Zu dokumentieren':'Manuell dokumentiert',s.evidence==='suggested'?'warning':'green')}</div></div><div class="section-bar ${tab==='overview'?'overview-bar':''}"><h1>${section[1]}</h1><span>${tab==='knowledge'?`${s.notes.length} ${s.notes.length===1?'dokumentierte Notiz':'dokumentierte Notizen'}`:tab==='server-keys'?`${serverKeyIds(s).length} ${serverKeyIds(s).length===1?'zugeordneter Schlüssel':'zugeordnete Schlüssel'}`:tab==='history'?`${s.history.length} Änderungen`:tab==='git'?`${(s.repositories||[]).length} ${(s.repositories||[]).length===1?'Repository':'Repositories'}`:''}</span></div><div class="tab-content">${tab==='overview'?overview(s,key):tab==='server-keys'?serverKeysView(s,key):tab==='access'?accessView(s,key)+productivity.credentialsView(s.id):tab==='knowledge'?knowledgeView(s):tab==='git'?features.gitView(s)+productivity.credentialsView(s.id):tab==='agent'?features.aiView(s):tab==='maintenance'?productivity.maintenanceView(s.id):historyView(s)}</div><div class="detail-footer"><div>${icon('book')}<span>Quelle: ${e(s.source)}<small>Dokumentierter Stand · keine Live-Verbindungsprüfung</small></span></div><button class="button small" data-action="note">${icon('plus')} Änderung notieren</button></div>`;
}
function serverKeysView(s){
  const keys=data.keys.filter(k=>serverKeyIds(s).includes(k.id));
  return `<div class="section-title"><h3>SSH- und Git-Schlüssel für ${e(s.name)}</h3><button class="button small" data-action="edit-server">${icon('edit')} Serverzugang bearbeiten</button></div>${keys.length?keys.map(key=>`<article class="server-key-record"><div class="key-record-heading"><span class="key-record-symbol">${icon('key')}</span><div><h3>${e(key.name)}</h3><p>${e(key.purpose)}</p></div>${badge(key.type)}</div><div class="fingerprint"><span>Öffentlicher Fingerprint</span><code>${e(key.fingerprint)}</code></div><dl class="key-facts"><div><dt>Verwendung auf diesem Server</dt><dd>${keyContexts(s,key.id).map(e).join('<br>')}</dd></div><div><dt>Belegzustand</dt><dd>${s.evidence==='suggested'?'Vorgeschlagen':'Manuell dokumentiert'}</dd></div><div><dt>Erfasst am</dt><dd>${e(key.created)}</dd></div></dl><button class="button" data-action="edit-linked-key" data-id="${e(key.id)}">${icon('edit')} Schlüsselmetadaten bearbeiten</button>${features.keyButtons(key)}<div class="record-actions">${features.button('import-private','Privaten Anteil zu diesem Fingerprint importieren','shield',`data-id="${e(key.id)}"`)}</div></article>`).join(''):'<div class="empty">'+icon('key')+'<h3>Noch kein Schlüssel zugeordnet</h3><p>Importiere einen SSH-Schlüssel oder wähle ihn in den Server- beziehungsweise Git-Zugängen aus.</p></div>'}<div class="record-actions">${features.button('import-linked-private','Neuen privaten Server-Schlüssel importieren','shield')}${features.button('import-linked-public','Neuen öffentlichen Server-Schlüssel importieren','key')}</div><p class="inline-footnote">Private Anteile werden ausschließlich im verschlüsselten Tresor gespeichert. Die Beispiel-Fingerprints sind Platzhalter.</p>`;
}
function accessCard(s,key) {
  return `<div class="access-card"><div class="endpoint"><span class="endpoint-symbol">${icon(s.protocol==='SSH'?'terminal':'monitor')}</span><code>${e(s.user || 'konto-offen')}@${e(s.host)}:${s.port}</code><button class="icon-button" data-action="connection" aria-label="Verbindungsdetails öffnen">${icon('copy')}</button></div><div class="key-line"><span class="key-symbol">${icon('key')}</span><div><strong>${e(key?.name || (s.protocol === 'RDP' ? 'Zugangsdaten separat verwalten' : 'Kein Schlüssel zugeordnet'))}</strong><code>${e(key?.fingerprint || 'Noch kein belegter Zugang')}</code></div><button class="button small" data-action="${key ? 'key-details' : 'edit-server'}">${key?'Schlüssel ansehen':'Zuordnen'} ${icon(key?'chevron':'edit')}</button></div></div>`;
}
function overview(s,key) {
  const linkedKeys=serverKeyIds(s).map(id=>data.keys.find(k=>k.id===id)).filter(Boolean),repos=s.repositories||[],lastNote=s.notes.filter(n=>!n.archived).at(-1);
  const linkRow=(section,ico,title,subtitle,count)=>`<button class="resource-link resource-${section}" data-tab="${section}"><span class="resource-icon">${icon(ico)}</span><span class="resource-text"><strong>${title}</strong><small title="${e(subtitle)}">${e(subtitle)}</small></span>${count===null?'':`<span class="resource-count">${count}</span>`}${icon('chevron')}</button>`;
  return `<div class="overview-layout"><div class="overview-primary"><section class="access-section"><div class="section-title"><h3>${icon('key')}Zugang</h3></div>${accessCard(s,key)}<div class="network-note">${icon('info')} ${e(s.network || 'Voraussetzungen noch nicht dokumentiert')}</div></section><details class="system-section"><summary>Serverdaten</summary><div class="section-title"><h3>${icon('server')}Serverdaten</h3><button class="button small" data-action="edit-server">${icon('edit')} Bearbeiten</button></div><dl class="info-grid"><div class="fact-os">${icon('monitor')}<dt>Betriebssystem</dt><dd>${e(s.os || 'Nicht angegeben')}</dd></div><div class="fact-role">${icon('cube')}<dt>Rolle</dt><dd>${e(s.role || 'Nicht angegeben')}</dd></div><div class="fact-host">${icon('network')}<dt>Zieladresse</dt><dd><code>${e(s.host)}</code></dd></div><div class="fact-env">${icon('layers')}<dt>Umgebung</dt><dd>${e(s.environment)}</dd></div><div class="info-wide fact-network">${icon('lock')}<dt>Erreichbarkeit</dt><dd>${e(s.network || 'Nicht dokumentiert')}</dd></div><div class="info-wide fact-services"><dt>Dienste</dt><dd class="services">${s.services.length ? s.services.map(x=>badge(x)).join('') : 'Nicht angegeben'}<button class="icon-button" data-action="edit-server" aria-label="Dienste bearbeiten">${icon('plus')}</button></dd></div></dl></details></div><aside class="overview-secondary"><section class="resources-section"><div class="section-title"><h3>${icon('link')}Zuordnungen</h3></div>${linkRow('server-keys','key','Schlüssel',linkedKeys[0]?.name||'Noch kein Schlüssel zugeordnet',linkedKeys.length)}${linkRow('git','git','Git-Repositories',repos[0]?.name||'Nicht zugeordnet',repos.length)}${linkRow('knowledge','book','Dokumentation',lastNote?.title||'Keine Notizen',s.notes.length)}</section>${lastNote?`<section class="knowledge-preview"><div class="section-title"><h3>${icon('document')}Letzte Notiz</h3><button class="text-button" data-tab="knowledge">Alle Notizen ${icon('chevron')}</button></div><h4>${e(lastNote?.title||'Keine Notizen')}</h4><p>${e(lastNote?lastNote.text.slice(0,220)+(lastNote.text.length>220?'…':''):'Zu diesem Server sind noch keine Notizen gespeichert.')}</p><div class="note-preview-footer">${lastNote?`<span>${e(lastNote.date)}</span><span>${e(lastNote.source)}</span>`:`<button class="text-button" data-action="note">${icon('plus')} Erste Notiz erstellen</button>`}</div></section>`:''}</aside></div>`;
}
function accessView(s,key) { return `<div class="section-title"><h3>Dokumentierter Zugang</h3>${badge('SSH-Anmeldung prüfbar')}</div>${accessCard(s,key)}<div class="notice">${icon('info')}<div><strong>Verbindung</strong><p>Prüfe die Verbindung mit dem zugeordneten privaten Schlüssel und einem bestätigten Hostschlüssel. Den kontrollierten SSH-Zugriff für Codex oder Claude Code richtest du unter KI-Freigabe ein.</p></div></div><button class="button primary" data-action="connection">${icon('terminal')} Verbindungsdetails</button><div class="section-title info-heading"><h3>Schlüsselzuordnung</h3></div><p class="muted">Die Zuordnung bleibt beim Umbenennen erhalten. Der Belegzustand „Dokumentiert“ bestätigt keine Anmeldung.</p><button class="button" data-action="edit-server">${icon('edit')} Zugang bearbeiten</button>`; }
function knowledgeView(s) {
 const notes=s.notes.filter(n=>Boolean(n.archived)===showArchivedNotes&&`${n.title} ${n.text} ${n.source}`.toLocaleLowerCase('de').includes(noteQuery.toLocaleLowerCase('de')));
 return `<div class="section-title"><h3>Notizen und Betriebswissen</h3><button class="button small" data-action="note">${icon('plus')} Notiz hinzufügen</button></div><div class="note-tools"><label class="global-search">${icon('search')}<input id="note-search" type="text" value="${e(noteQuery)}" placeholder="In diesen Notizen suchen" aria-label="Notizen durchsuchen"></label><label class="confirm-line"><input id="archived-notes" type="checkbox" ${showArchivedNotes?'checked':''}> Archiv (${s.notes.filter(n=>n.archived).length})</label></div>${notes.map(n=>`<article class="note"><div class="section-title"><h3>${e(n.title)}</h3><div class="actions"><button class="button small" data-action="edit-note" data-id="${e(n.id)}">${icon('edit')} Bearbeiten</button><button class="button small" data-action="archive-note" data-id="${e(n.id)}">${icon(n.archived?'upload':'inbox')} ${n.archived?'Wiederherstellen':'Archivieren'}</button></div></div><p>${e(n.text)}</p><div>${icon('book')} ${e(n.source)} <span>${e(n.date)}</span></div><div class="note-attachments">${(n.attachments||[]).map(a=>`<div class="attachment-row"><span>${icon('document')} ${e(a.name)} <small>${Math.ceil(a.size/1024)} KB</small></span><button class="button small" data-action="export-attachment" data-id="${e(a.id)}">Speichern</button><button class="button small" data-action="delete-attachment" data-id="${e(a.id)}" data-note="${e(n.id)}">Entfernen</button></div>`).join('')}<button class="button small" data-action="import-attachment" data-note="${e(n.id)}">${icon('upload')} Anhang hinzufügen</button><small class="muted">Maximal 1 MiB pro Datei, 5 MiB insgesamt. Verschlüsselt gespeichert.</small></div></article>`).join('')||`<div class="empty">${icon('book')}<h3>${showArchivedNotes?'Keine archivierten Notizen':'Keine passenden Notizen'}</h3><p>Füge eine Betriebsnotiz hinzu oder ändere die Suche.</p></div>`}`;
}
function historyView(s) { return `<div class="section-title"><h3>Änderungsverlauf</h3><span>${s.history.length} Einträge</span></div>${s.history.length ? `<ol class="timeline">${[...s.history].reverse().map(h=>`<li><span class="timeline-dot"></span><div><strong>${e(h.text)}</strong><small>${e(h.date)} · Lokal dokumentiert</small></div></li>`).join('')}</ol>` : `<div class="empty">${icon('clock')}<h3>Noch keine Änderungen</h3><p>Bearbeitungen und neue Notizen erscheinen hier.</p></div>`}`; }
function keysView() {
  const found = data.keys.filter(k=>`${k.name} ${k.fingerprint} ${k.purpose}`.toLowerCase().includes(query.toLowerCase()));
  if (!found.some(k=>k.id===keySelected)) keySelected=found[0]?.id;
  const key=data.keys.find(k=>k.id===keySelected), used=data.servers.filter(s=>serverKeyIds(s).includes(keySelected));
  return `<div class="page-header"><div><div class="breadcrumb">Arbeitsbereich ${icon('chevron')} Schlüssel</div><h1>Schlüssel<span class="count-pill">${found.length}</span></h1></div><div class="actions">${features.button('import-private','Privaten Schlüssel importieren','shield')}${features.button('import-public','Öffentlichen Schlüssel importieren','upload')}${features.button('generate-key','Schlüssel erzeugen','plus')}<button class="button" data-action="new-key">Metadaten erfassen</button></div></div><div class="inventory"><section class="server-list"><div class="list-heading"><strong>Öffentliche Metadaten</strong></div>${found.map(k=>`<button class="server-row ${k.id===keySelected?'selected':''}" data-key="${e(k.id)}"><span class="server-tile">${icon('key')}</span><span class="server-row-text"><strong>${e(k.name)}</strong><small>${e(k.type)}${k.archived?' · Archiviert':''}</small><span class="row-access">${data.servers.filter(s=>serverKeyIds(s).includes(k.id)).length} ${data.servers.filter(s=>serverKeyIds(s).includes(k.id)).length===1?'Verwendung':'Verwendungen'}</span></span></button>`).join('') || '<div class="empty">Keine Schlüssel gefunden.</div>'}</section><section class="server-detail key-detail">${key ? `<div class="detail-heading"><div class="breadcrumb">${icon('key')} Schlüssel</div><div class="detail-title"><div><h2>${e(key.name)}</h2><p>${e(key.purpose)}</p></div><button class="icon-button" data-action="edit-key" aria-label="Schlüssel bearbeiten">${icon('edit')}</button></div>${badge(key.type)} ${key.archived?badge('Archiviert','warning'):''}</div><div class="tab-content">${features.keyButtons(key)}<div class="fingerprint"><span>Öffentlicher Fingerprint</span><code>${e(key.fingerprint)}</code></div><div class="section-title info-heading"><h3>Bekannte Verwendungen</h3><span>${used.length} Server</span></div>${used.map(s=>`<button class="usage-row" data-open-server="${e(s.id)}">${icon('server')}<div><strong>${e(s.name)}</strong><small>${e(keyContexts(s,key.id).join(' / '))} · ${e(s.project)}</small></div>${badge('Dokumentiert','green')}${icon('chevron')}</button>`).join('') || `<div class="empty">${icon('inbox')}<h3>Verwendung noch offen</h3><p>Ordne diesen Schlüssel über die Bearbeitung eines Servers zu.</p></div>`}<div class="notice">${icon('shield')}<div><strong>Private Schlüssel bleiben im Tresor</strong><p>Der gesamte Arbeitsbereich ist verschlüsselt. Öffentliche JSON-Exporte enthalten Metadaten; private Schlüssel werden nur in verschlüsselten Exporten übertragen.</p></div></div></div>` : '<div class="empty">Erfasse einen öffentlichen Fingerprint, um eine Verwendung zu dokumentieren.</div>'}</section></div>`;
}
function issuesView() { const list=issues(data); return `<div class="page-header"><div><div class="breadcrumb">Arbeitsbereich ${icon('chevron')} Klärung</div><h1>Noch zu klären<span class="count-pill">${list.length}</span></h1></div></div><section class="wide-panel">${list.map(i=>`<button class="issue-row" data-${i.kind==='server'?'open-server':'open-key'}="${e(i.id)}"><span class="issue-icon">${icon(i.kind==='key'?'key':'inbox')}</span><div><h3>${e(i.title)}</h3><p>${e(i.text)}</p></div><span class="issue-action">Ansehen ${icon('chevron')}</span></button>`).join('') || `<div class="empty">${icon('check')}<h2>Alle offenen Punkte geklärt</h2><p>Alle Schlüssel haben eine dokumentierte Verwendung und alle Zugänge sind erfasst.</p></div>`}<div class="panel-foot">Dokumentierte Angaben ersetzen keine technische Zugangsprüfung.</div></section>`; }
function settingsView() {return `<section class="workflow-settings"><h2>Arbeitsbereich</h2><div class="actions">${productivity.button('recovery','Sicherungen und Rückfallkopien','clock')}${productivity.button('templates','Servervorlagen','layers')}</div></section>`+features.settingsView(nativeInfo);}
function showDialog(title, body, onSubmit, submit='Speichern') {
  if(!isUnlocked())return;
  dialog.innerHTML=`<form id="dialog-form"><div class="modal-heading"><div><h2>${e(title)}</h2></div><button type="button" class="icon-button" data-close aria-label="Schließen">${icon('close')}</button></div><div class="modal-body">${body}</div><p id="dialog-error" class="dialog-error" role="alert" aria-live="polite"></p><div class="modal-actions"><button type="button" class="button" data-close>Abbrechen</button>${onSubmit?`<button class="button primary" type="submit">${e(submit)}</button>`:''}</div></form>`;
  dialog.querySelectorAll('[data-close]').forEach(b=>b.onclick=()=>dialog.close());
  dialog.querySelector('form').onsubmit=async event=>{event.preventDefault();const form=event.target;const errorNode=form.querySelector('#dialog-error');errorNode.textContent='';const buttons=[...form.querySelectorAll('button')];buttons.forEach(b=>b.disabled=true);try{await onSubmit?.(new FormData(form));}catch(error){if(errorNode.isConnected){errorNode.textContent=String(error);errorNode.scrollIntoView({block:'nearest'});}else{toast(String(error));setTimeout(()=>{const gateError=document.querySelector('#master-error');if(gateError)gateError.textContent=String(error);},100);}}finally{buttons.forEach(b=>b.disabled=false);}};
  dialog.showModal();
}
const field=(label,name,value='',extra='')=>`<label class="field">${label}<input name="${name}" value="${e(value)}" ${extra}></label>`;
const select=(label,name,options,value)=>`<label class="field">${label}<select name="${name}" aria-label="${label}">${options.map(([val,label])=>`<option value="${e(val)}" ${val===value?'selected':''}>${e(label)}</option>`).join('')}</select></label>`;
function editServer(isNew=false,defaults=null) {
  const s=isNew?{name:'',host:'',port:22,user:'',protocol:'SSH',project:project||'Meine Server',environment:'Unbekannt',os:'',purpose:'',role:'',network:'',keyId:'',services:[],...defaults,host:'',keyId:''}:data.servers.find(s=>s.id===selected); if(!s)return;
  showDialog(isNew?'Server hinzufügen':`${s.name} bearbeiten`,`<p class="form-hint">${isNew?'Name und Adresse genügen. Den Zugang kannst du später ergänzen.':'Serverangaben und dokumentierten Zugang bearbeiten.'}</p><div class="form-grid">${field('Servername','name',s.name,'required maxlength="100"')}${field('Zieladresse','host',s.host,'required maxlength="255" pattern="[^\\s]+"')}</div><details class="server-form-details" ${isNew?'':'open'}><summary>Zugang und weitere Angaben</summary><div class="form-grid">${select('Verbindung','protocol',['SSH','RDP','HTTPS'].map(x=>[x,x]),s.protocol)}${field('Port','port',s.port,'type="number" min="1" max="65535" required')}${field('Benutzername','user',s.user,'maxlength="100"')}${field('Sammlung','project',s.project,'required maxlength="100"')}${field('Betriebssystem','os',s.os,'maxlength="100"')}${field('Rolle','role',s.role,'maxlength="100"')}${select('Umgebung','environment',['Produktion','Infrastruktur','Test','Unbekannt'].map(x=>[x,x]),s.environment)}${select('Schlüssel','keyId',[['','Kein Schlüssel'],...data.keys.filter(k=>!k.archived||k.id===s.keyId).map(k=>[k.id,k.name])],s.keyId)}</div>${field('Verantwortlich','owner',s.owner||'','maxlength="200"')}${field('Zweck','purpose',s.purpose,'maxlength="500"')}${field('Voraussetzungen, z. B. VPN','network',s.network,'maxlength="500"')}${field('Dienste, durch Komma getrennt','services',s.services.join(', '),'maxlength="500"')}</details>`,
    async f=>{const values=Object.fromEntries(f);for(const k in values)values[k]=values[k].trim();values.port=Number(values.port);values.services=values.services.split(',').map(x=>x.trim()).filter(Boolean); if(!values.name||!values.host||!values.project)throw new Error('Bitte Servername, Zieladresse und Sammlung ausfüllen.'); if(data.servers.some(x=>x.id!==s.id&&x.name===values.name))throw new Error('Dieser Servername ist bereits vergeben.'); if(isNew){const entry={...values,id:uid(),evidence:'documented',source:'Manuell erfasst',notes:[],history:[{text:'Server angelegt',date:today()}]};data.servers.push(entry);selected=entry.id;expandedServers.add(selected);tab='overview';}else{Object.assign(s,values,{evidence:'documented',source:'Manuell erfasst'});s.history.push({text:'Serverinformationen und Zugang bearbeitet',date:today()});}project='';view='servers';query='';clearFleetFilters();const saved=await save();dialog.close();render();if(saved)toast('Server gespeichert.');});
  dialog.querySelector('select[name=protocol]').addEventListener('change',ev=>{dialog.querySelector('input[name=port]').value={SSH:22,RDP:3389,HTTPS:443}[ev.target.value];});
}
function editKey(isNew=false, serverContext=false) {
  const k=isNew?{name:'',fingerprint:'',purpose:'',type:'Ed25519'}:data.keys.find(k=>k.id===keySelected);if(!k)return;
  showDialog(isNew?'Schlüsselmetadaten erfassen':'Schlüssel bearbeiten',`<p class="form-hint">Nur öffentliche Metadaten. Es wird kein Schlüssel erzeugt oder importiert.</p>${field('Name','name',k.name,'required maxlength="100"')}${field('Öffentlicher Fingerprint','fingerprint',k.fingerprint,`required maxlength="200" ${k.publicKey?'readonly aria-describedby="fingerprint-help"':''} pattern="SHA256:[A-Za-z0-9+/=_-]+" placeholder="SHA256:…"`)}<p id="fingerprint-help" class="form-hint">${k.publicKey?'Der Fingerprint wurde aus dem öffentlichen Schlüssel berechnet und ist unveränderbar.':'Manuell erfasste Fingerprints sind noch nicht technisch bestätigt.'}</p>${select('Schlüsseltyp','type',['Ed25519','RSA','ECDSA'].map(x=>[x,x]),k.type)}${field('Zweck','purpose',k.purpose,'required maxlength="500"')}`,async f=>{const values=Object.fromEntries(f);for(const n in values)values[n]=values[n].trim();if(!values.name||!values.purpose)throw new Error('Bitte Name und Zweck ausfüllen.');if(data.keys.some(x=>x.id!==k.id&&x.fingerprint===values.fingerprint))throw new Error('Dieser Fingerprint ist bereits erfasst.');if(isNew){const entry={...values,id:uid(),created:today()};data.keys.push(entry);keySelected=entry.id;if(serverContext){const server=data.servers.find(s=>s.id===selected);server.keyId=entry.id;server.history.push({text:`Schlüssel zugeordnet: ${entry.name}`,date:today()});}}else Object.assign(k,values);const saved=await save();if(serverContext){view='servers';tab='server-keys';expandedServers.add(selected);}else{view='keys';project='';query='';}dialog.close();render();if(saved)toast('Schlüsselmetadaten gespeichert.');});
}
function addNote(id){
 const s=data.servers.find(s=>s.id===selected);if(!s)return;const existing=s.notes.find(n=>n.id===id),n=existing||{title:'',text:'',source:'Eigene Notiz'};
 showDialog(existing?'Notiz bearbeiten':'Änderung notieren',`${field('Titel','title',n.title,'required maxlength="150"')}<label class="field">Was ist wichtig?<textarea name="text" rows="7" required maxlength="10000">${e(n.text)}</textarea></label>${field('Quelle','source',n.source,'required maxlength="200"')}<p class="form-hint">Notizen werden mit dem Arbeitsbereich verschlüsselt. Ein öffentlicher Katalogexport enthält auch diese Texte.</p>`,async f=>{const values=Object.fromEntries(f);for(const k in values)values[k]=values[k].trim();if(!values.title||!values.text||!values.source)throw new Error('Bitte Titel, Text und Quelle ausfüllen.');if(existing)Object.assign(existing,values,{date:today()});else s.notes.push({...values,id:uid(),date:today()});s.history.push({text:`Notiz ${existing?'bearbeitet':'hinzugefügt'}: ${values.title}`,date:today()});const saved=await save();tab='knowledge';noteQuery='';showArchivedNotes=Boolean(existing?.archived);dialog.close();render();if(saved)toast('Notiz gespeichert.');});
}
async function archiveNote(id){const s=data.servers.find(s=>s.id===selected),note=s?.notes.find(n=>n.id===id);if(!note)return;note.archived=!note.archived;s.history.push({text:`Notiz ${note.archived?'archiviert':'wiederhergestellt'}: ${note.title}`,date:today()});await save();render();}
async function noteAttachment(action,ds){
 const s=data.servers.find(s=>s.id===selected),note=s?.notes.find(n=>n.id===ds.note);
 try {
  if(action==='export-attachment'){if(await invoke('export_note_attachment',{id:ds.id}))toast('Anhang gespeichert.');return;}
  if(action==='import-attachment'){
   if(!note||!await save())return;const attachment=await invoke('import_note_attachment',{serverId:s.id,noteId:note.id});if(!attachment)return;note.attachments??=[];note.attachments.push(attachment);const saved=await save();render();if(saved)toast('Anhang verschlüsselt gespeichert.');return;
  }
  const attachment=note?.attachments?.find(a=>a.id===ds.id);if(!attachment)return;
  showDialog('Anhang entfernen?',`<p>${e(attachment.name)} wird aus dieser Notiz und dem lokalen Arbeitsbereich entfernt.</p>`,async()=>{if(!await save())throw new Error('Bitte zuerst ausstehende Änderungen speichern.');note.attachments=note.attachments.filter(a=>a.id!==ds.id);const saved=await save();if(!saved){dialog.close();render();return;}await invoke('delete_note_attachment',{id:ds.id});dialog.close();render();if(saved)toast('Anhang entfernt.');},'Anhang entfernen');
 }catch(error){toast(String(error));}
}
function connection(){features.connectionDialog();}
function importDialog(){showDialog('SSH-Konfiguration importieren',`<p class="form-hint">Wähle eine SSH-Konfiguration oder füge ihren Inhalt ein. Eine Vorschau erscheint vor der Übernahme. Private Schlüssel werden nicht eingelesen.</p><button class="button file-picker" id="ssh-file" type="button">${icon('folder')} Konfigurationsdatei wählen</button><label class="field">SSH-Konfiguration<textarea name="config" rows="9" maxlength="500000" required placeholder="Host apps-01&#10;  HostName 192.0.2.20&#10;  User deploy&#10;  Port 22"></textarea></label>`,async f=>{const text=String(f.get('config'));if(/-----BEGIN .*PRIVATE KEY-----/.test(text)){toast('Private Schlüssel werden nicht importiert. Bitte eine SSH-Konfiguration wählen.');return;}previewImport(parseSSH(text));},'Vorschau anzeigen');dialog.querySelector('#ssh-file').onclick=async()=>{try{const text=await pickTextFile('ssh');if(text!==null)dialog.querySelector('textarea').value=text;}catch(error){toast(String(error));}};}
function previewImport(parsed){dialog.close();const rows=parsed.rows.filter(r=>r.host&&r.name);showDialog('Import prüfen',`<p class="form-hint">${rows.length} Host-Einträge gefunden. Bestehende Namen und identische Ziele werden übersprungen. Schlüsselpfade bleiben unbestätigte Notizen.</p>${rows.length?`<div class="import-rows">${rows.map((r,i)=>`<label class="import-row"><input type="checkbox" name="row" value="${i}" checked><span><strong>${e(r.name)}</strong><code>${e(r.user||'?')}@${e(r.host)}:${r.port}</code></span>${badge('Vorgeschlagen','warning')}</label>`).join('')}</div>`:'<div class="empty">Keine konkreten Host-Blöcke gefunden. Bitte die Konfiguration prüfen.</div>'}${parsed.warnings.length?`<div class="import-warnings"><strong>Hinweise zum Import</strong><ul>${parsed.warnings.map(w=>`<li>${e(w)}</li>`).join('')}</ul></div>`:''}`,rows.length?async f=>{const chosen=f.getAll('row').map(i=>rows[Number(i)]);if(!chosen.length){toast('Bitte mindestens einen Eintrag auswählen.');return;}const result=importRows(data,chosen);const saved=await save();query='';project='';clearFleetFilters();view='servers';dialog.close();render();if(saved)toast(`${result.added} Server importiert, ${result.skipped} vorhandene Einträge übersprungen.`);}:null,'Auswahl importieren');}
async function exportData(){
  try{if(await exportCatalog(data))toast('Unverschlüsselter Katalog exportiert.');}catch(error){toast(`Export fehlgeschlagen: ${error}`);}
}
async function restoreDialog(){
  try{
    if(data&&!await save())return;
    const text=await pickTextFile('catalog');if(text===null)return;
    const restored=JSON.parse(text);if(!validData(restored))throw new Error('Ungültige Katalogstruktur.');for(const server of restored.servers)server.notes=server.notes.map(({attachments,...note})=>note);
    if(dialog.open)dialog.close();
    showDialog('Katalog ersetzen?',`<div class="notice">${icon('info')}<div><strong>${restored.servers.length} Server und ${restored.keys.length} Schlüsselmetadaten</strong><p>Der aktuelle Katalog${data ? ` mit ${data.servers.length} Servern` : ''} wird ersetzt. Seine vorherige Fassung bleibt verschlüsselt erhalten. JSON übernimmt keine Anhänge; nutze dafür eine Komplettsicherung.</p></div></div>`,async()=>{
      data=restored;
      if(!await save()){dialog.close();render();toast('Katalogübernahme wartet auf erfolgreiches Speichern.');return;}
      selected=data.servers[0]?.id;keySelected=data.keys[0]?.id;dialog.close();view='servers';project='';query='';clearFleetFilters();render();toast('Katalog wiederhergestellt.');
    },'Katalog ersetzen');
  }catch(error){toast(`Wiederherstellung fehlgeschlagen: ${error}`);}
}
app.addEventListener('keydown',ev=>{
  if(ev.target.closest('.server-tree')&&['ArrowDown','ArrowUp','Home','End'].includes(ev.key)){
    const items=[...app.querySelectorAll('.tree-server,.tree-section,.server-extras>summary')].filter(item=>!item.closest('.server-extras:not([open])')||item.tagName==='SUMMARY'),index=items.indexOf(ev.target);
    if(index>=0){ev.preventDefault();items[ev.key==='Home'?0:ev.key==='End'?items.length-1:Math.max(0,Math.min(items.length-1,index+(ev.key==='ArrowDown'?1:-1)))]?.focus();return;}
  }
  if(ev.target.id==='search'&&ev.key==='Escape'&&query){ev.preventDefault();query='';render();document.querySelector('#search')?.focus();return;}
  const node=ev.target.closest('.tree-server');
  if(node&&['ArrowLeft','ArrowRight'].includes(ev.key)){ev.preventDefault();if(ev.key==='ArrowRight')expandedServers.add(node.dataset.server);else expandedServers.delete(node.dataset.server);const id=node.dataset.server;render();app.querySelector(`[data-server="${CSS.escape(id)}"]`)?.focus();}
});
app.addEventListener('click',async ev=>{
  if(ev.target.closest('.brand')){ev.preventDefault();view='servers';project='';query='';clearFleetFilters();render();return;}
  const b=ev.target.closest('button');if(!b)return;
  if(b.dataset.view){view=b.dataset.view;project='';query='';render();return;}
  if(b.hasAttribute('data-project')){project=b.dataset.project;view='servers';query='';render();return;}
  if(b.dataset.server){const id=b.dataset.server;if(expandedServers.has(id)&&selected===id)expandedServers.delete(id);else expandedServers.add(id);selected=id;view='servers';tab='overview';render();app.querySelector(`[data-server="${CSS.escape(id)}"]`)?.focus();return;}
  if(b.dataset.serverSection){selected=b.dataset.serverSection;tab=b.dataset.section;view='servers';expandedServers.add(selected);render();app.querySelector(`[data-server-section="${CSS.escape(selected)}"][data-section="${CSS.escape(tab)}"]`)?.focus();return;}
  if(b.dataset.tab){tab=b.dataset.tab;render();return;}
  if(b.dataset.key){keySelected=b.dataset.key;render();return;}
  if(b.dataset.openServer){view='servers';project='';query='';clearFleetFilters();if(data.servers.find(s=>s.id===b.dataset.openServer)?.archived)fleetFilters.archive='archived';selected=b.dataset.openServer;expandedServers.add(selected);tab='overview';render();return;}
  if(b.dataset.openKey){view='keys';project='';query='';keySelected=b.dataset.openKey;render();return;}
  const action=b.dataset.action;
  if(action==='toggle-filters'){filtersOpen=!filtersOpen;render();document.querySelector('[data-action="toggle-filters"]')?.focus();return;}
  if(action==='favorites-only'){fleetFilters.favoritesOnly=!fleetFilters.favoritesOnly;view='servers';render();document.querySelector('[data-action="favorites-only"]')?.focus();return;}
  if(action==='reset-filters'){project='';query='';clearFleetFilters();view='servers';render();document.querySelector('#search')?.focus();return;}
  if(action==='toggle-favorite'){
    const server=data.servers.find(s=>s.id===selected);if(!server)return;
    server.favorite=!server.favorite;const pending=save();render();document.querySelector('[data-action="toggle-favorite"]')?.focus();
    if(await pending)toast(server.favorite?'Server als Favorit gespeichert.':'Server aus Favoriten entfernt.');
    return;
  }
  if(action?.startsWith('p-')){try{await productivity.action(action,b.dataset);}catch(error){toast(String(error));}return;}
  if(action?.startsWith('x-')){await features.action(action,b.dataset);return;}
  if(action==='retry-save'){const saved=await save();render();if(saved)toast('Katalog gespeichert.');}else if(action==='new-server')productivity.chooseTemplate();else if(action==='edit-server')editServer();else if(action==='new-key')editKey(true);else if(action==='edit-key')editKey();else if(action==='note')addNote();else if(action==='edit-note')addNote(b.dataset.id);else if(action==='archive-note')await archiveNote(b.dataset.id);else if(['import-attachment','export-attachment','delete-attachment'].includes(action))await noteAttachment(action,b.dataset);else if(action==='connection')connection();else if(action==='import')importDialog();else if(action==='settings'){view='settings';project='';query='';render();}else if(action==='key-details'){tab='server-keys';expandedServers.add(selected);render();}else if(action==='edit-linked-key'){keySelected=b.dataset.id||data.servers.find(s=>s.id===selected)?.keyId;editKey(false,true);}else if(action==='new-linked-key'){editKey(true,true);}else if(action==='export')exportData();else if(action==='restore')restoreDialog();
});
document.addEventListener('keydown',ev=>{if((ev.ctrlKey||ev.metaKey)&&ev.key.toLowerCase()==='k'){ev.preventDefault();if(dialog.open)return;document.querySelector('#search')?.focus();}});
async function initialize(options={}){
  initialization?.abort();
  const controller=new AbortController();initialization=controller;gateUnlocking=false;
  const startedEpoch=workspaceEpoch;
  const current=()=>!controller.signal.aborted&&startedEpoch===workspaceEpoch;
  try {
    await ensureMaster({...options,signal:controller.signal,onUnlocking:value=>{if(current())gateUnlocking=value;}});
    if(!current())return;
    app.innerHTML='<div class="startup"><h1>IT-Organizer Pro</h1><p>Lokaler Katalog wird geöffnet …</p></div>';
    nativeInfo=await appInfo();
    if(!current()||!isUnlocked())return;
    const text=await loadCatalog();
    if(!current()||!isUnlocked())return;
    data=text===null?emptyData():JSON.parse(text);
    if(!validData(data))throw new Error('Die vorhandene Katalogdatei ist beschädigt.');
    const status=await invoke('master_status');
    if(!current()||!isUnlocked())return;
    saveState.reset({unsaved:status.pendingSave,error:'Ein verschlüsselter Entwurf wurde wiederhergestellt. Bitte erneut speichern.'});
    if(text===null&&!await save())throw new Error('Das App-Datenverzeichnis ist nicht beschreibbar.');
    if(!current()||!isUnlocked())return;
    selected=data.servers[0]?.id;keySelected=data.keys[0]?.id;if(selected)expandedServers.add(selected);await features.refresh();await productivity.refresh();if(current()&&isUnlocked())render();
  }catch(error){
    if(!current())return;
    data=undefined;
    app.innerHTML=`<div class="startup"><h1>Katalog konnte nicht geöffnet werden</h1><p>${e(error)}</p><p>Vorhandene Dateien bleiben erhalten. Eine Komplettsicherung kann auch bei beschädigtem Katalog oder Tresor wiederhergestellt werden.</p><div class="actions"><button id="retry-load" class="button">Erneut versuchen</button><button id="recover-workspace" class="button primary">Komplettsicherung wiederherstellen</button><button id="recover-catalog" class="button">JSON-Katalog öffnen</button></div></div>`;
    document.querySelector('#retry-load').onclick=()=>{window.__IT_ORGANIZER_READY__=initialize().then(()=>features.init());};
    document.querySelector('#recover-workspace').onclick=async()=>{recoveryRequested=true;await lockApplication();};
    document.querySelector('#recover-catalog').onclick=()=>restoreDialog();
    throw error;
  }finally{
    if(initialization===controller){initialization=null;gateUnlocking=false;}
  }
}
window.__IT_ORGANIZER_READY__=initialize().then(()=>features.init());
window.__IT_ORGANIZER_READY__.catch(()=>{});
window.addEventListener('beforeunload',event=>{if(unsaved||saveInProgress){event.preventDefault();event.returnValue='Änderungen sind noch nicht gespeichert.';}});

export { features };

let relocking=false;
window.addEventListener('organizer-locked',async()=>{
 // Invalidate saves immediately, including duplicate signals. The old catalog
 // capability remains available until stageCatalogDraft captures it below.
 setUnlocked(false);
 if(relocking||(!data&&!gateUnlocking&&app.querySelector('.lock-screen')))return;
 relocking=true;workspaceEpoch++;initialization?.abort();
 let pendingDraft=Promise.resolve();
 if(data&&(unsaved||saveInProgress)){pendingDraft=stageCatalogDraft(data);}else clearCatalogSession();
 saveState.reset();
 data=undefined;clearFleetFilters();query='';project='';noteQuery='';showArchivedNotes=false;filtersOpen=false;expandedServers.clear();features.clearSensitiveState();productivity.clear();clearTimeout(toastTimer);const toastElement=document.querySelector('#toast');toastElement.textContent='';toastElement.classList.remove('show');document.querySelector('#save-error')?.remove();dialog.querySelectorAll('input,textarea').forEach(i=>i.value='');if(dialog.open)dialog.close();dialog.innerHTML='';
 app.innerHTML='<div class="startup"><h1>Arbeitsbereich gesperrt</h1><p>Ausstehende Änderungen werden verschlüsselt gesichert …</p></div>';
 let draftError='';
 try{await pendingDraft;}catch(error){draftError=`Entwurf konnte beim Sperren nicht gesichert werden: ${String(error)}`;}
 // Deduplicate only the reset/staging phase. Another lock during the next
 // unlock or catalog load must cancel that initialization and rebuild the gate.
 relocking=false;
 const recovery=recoveryRequested;recoveryRequested=false;
 window.__IT_ORGANIZER_READY__=initialize({recovery,message:draftError}).then(()=>features.init());
 window.__IT_ORGANIZER_READY__.catch(()=>{});
});
listenNative('app-locked',()=>window.dispatchEvent(new Event('organizer-locked')));
let lastActivity=0;
for(const event of ['pointerdown','keydown','wheel'])document.addEventListener(event,()=>{if(!isUnlocked()||Date.now()-lastActivity<10000)return;lastActivity=Date.now();invoke('master_activity').catch(()=>{});},{passive:true});
setInterval(async()=>{if(!isUnlocked())return;const checkedEpoch=workspaceEpoch;try{const status=await invoke('master_status');if(checkedEpoch===workspaceEpoch&&isUnlocked()&&!status.unlocked){setUnlocked(false);window.dispatchEvent(new Event('organizer-locked'));}}catch{}},15000);

export {initialize};
