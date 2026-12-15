import { spawn } from 'node:child_process';
import { mkdtemp, readFile, mkdir } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
const root = fileURLToPath(new URL('../../', import.meta.url));
const run = (command,args,options={}) => new Promise((resolve,reject)=>{
  const child=spawn(command,args,{cwd:root,stdio:'inherit',...options});
  child.on('error',reject);child.on('exit',(code,signal)=>code===0?resolve():reject(new Error(`${command}: ${signal||code}`)));
});
await run('npm',['run','prepare:frontend']);
await run('cargo',['build','--locked','--release','--features','custom-protocol,smoke-test','--manifest-path','classic/src-tauri/Cargo.toml']);
const dir=await mkdtemp(join(tmpdir(),'it-organizer-smoke-'));
const reportPath=join(dir,'report.json');
const binary=join(root,'classic/src-tauri/target/release/it-organizer-pro');
let smokeFailure;
try {
  await new Promise((resolve,reject)=>{
    const child=spawn(binary,[],{cwd:root,stdio:'inherit',env:{...process.env,IT_ORGANIZER_SMOKE_REPORT:reportPath}});
    const timer=setTimeout(()=>{child.kill('SIGTERM');reject(new Error('Die native Startprüfung hat nach 240 Sekunden kein Ergebnis geliefert.'));},240000);
    child.on('error',error=>{clearTimeout(timer);reject(error);});
    child.on('exit',(code,signal)=>{clearTimeout(timer);code===0?resolve():reject(new Error(`Native Prüfung: ${signal||code}`));});
  });
  const report=JSON.parse(await readFile(reportPath,'utf8'));
  if(!report.ok)throw new Error(JSON.stringify(report));
  await mkdir(join(root,'output'),{recursive:true});
  await import('node:fs/promises').then(fs=>fs.copyFile(reportPath,join(root,'output/native-smoke.json')));
  for(const name of ['new-server-light','empty-light','empty-dark','setup-light','overview-light','credentials','maintenance','recovery','fleet','overview','overview-wide','overview-compact','settings','keys','server-keys','access','knowledge','git','agent','approval','backup']) {
    await import('node:fs/promises').then(fs=>fs.copyFile(join(dir,`native-${name}.png`),join(root,`output/native-${name}.png`)));
  }
  console.log('Native Startprüfung bestanden:',report.checks.join(', '));
} catch(error) {
  try{console.error(await readFile(reportPath,'utf8'));}catch{}
  smokeFailure=error;
} finally {
  // Restore the production binary without the smoke-only command and script.
  await run('npm',['run','build']);
}
if(smokeFailure)throw smokeFailure;
