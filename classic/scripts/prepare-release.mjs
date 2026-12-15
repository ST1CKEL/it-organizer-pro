import './check-licenses.mjs';
import {spawnSync} from 'node:child_process';
import {readFile,copyFile,mkdir,writeFile,readdir} from 'node:fs/promises';
import {existsSync} from 'node:fs';
import {homedir} from 'node:os';
import {join} from 'node:path';
import {createHash} from 'node:crypto';
const {version}=JSON.parse(await readFile('classic/src-tauri/tauri.conf.json','utf8'));
if(process.platform!=='linux')process.exit(0);
const run=(command,args,options={})=>{const result=spawnSync(command,args,{stdio:'pipe',...options});if(result.status!==0)throw new Error(`${command} failed: ${result.stderr?.toString()}`);};
const key=process.env.TAURI_SIGNING_PRIVATE_KEY||join(homedir(),'.local/share/it-organizer-release/updater.key');
const env={...process.env,TAURI_SIGNING_PRIVATE_KEY:existsSync(key)?await readFile(key,'utf8'):key,TAURI_SIGNING_PRIVATE_KEY_PASSWORD:process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD||''};
const dest=`output/release/it-organizer-pro/${version}/linux`;
await mkdir(dest,{recursive:true});
const binary=`IT-Organizer-Pro-${version}-linux-x86_64`;
const rpm=`IT-Organizer-Pro-${version}-1.x86_64.rpm`;
await copyFile('output/linux/IT-Organizer-Pro',join(dest,binary));
await copyFile(`output/linux/${rpm}`,join(dest,rpm));
await copyFile('output/linux/LICENSE', join(dest, 'LICENSE'));
await copyFile('output/linux/licenses/THIRD-PARTY.txt', join(dest, 'THIRD-PARTY.txt'));
const archive=`IT-Organizer-Pro-${version}-linux-x86_64.tar.gz`;
// Never archive unrelated files left in output/linux/licenses by previous builds.
const fontNotices = (await readdir('assets/fonts'))
  .filter(name => name.includes('LICENSE') || name.endsWith('-OFL.txt') || name === 'UNICODE-FALLBACKS.json')
  .map(name => 'licenses/' + name);
run('tar', [
  '-czf', join(dest, archive), '--no-recursion', '-C', 'output/linux', 'IT-Organizer-Pro', 'LICENSE',
  'licenses/THIRD-PARTY.txt', ...fontNotices,
  '-C', '../../docs', '--transform=s/^CLASSIC[.]md$/README.md/', 'CLASSIC.md',
]);
for(const name of [binary,rpm])run('npx',['--no-install','tauri','signer','sign','--app-version',version,join(dest,name)],{env});
const sums=[];for(const name of [binary,rpm,archive,'LICENSE','THIRD-PARTY.txt'])sums.push(`${createHash('sha256').update(await readFile(join(dest,name))).digest('hex')}  ${name}`);
await writeFile(join(dest,'SHA256SUMS'),sums.join('\n')+'\n');
const platform=async name=>({url:`https://stickelbroeck.com/downloads/it-organizer-pro/${version}/linux/${name}`,signature:(await readFile(join(dest,`${name}.sig`),'utf8')).trim()});
await writeFile('output/release/it-organizer-pro/latest.json',JSON.stringify({version,notes:'Vereinfachter Einstieg ohne Beispieldaten oder Demo-Auswahl. Heller und dunkler Modus mit gespeicherter Auswahl. Ruhigere Serveransicht, zusätzliche Werkzeuge bei Bedarf und ein kompakter Dialog für neue Server. Vorhandene Daten bleiben erhalten. Linux-Version.',pub_date:new Date().toISOString(),platforms:{'linux-x86_64-rpm':await platform(rpm),'linux-x86_64-portable':await platform(binary)}},null,2)+'\n');
console.log(`Signierte Veröffentlichung ${version} unter output/release bereit.`);
