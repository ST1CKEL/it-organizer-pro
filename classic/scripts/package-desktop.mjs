import { copyFile, mkdir, chmod, readdir, rename } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { root } from '../../scripts/app-paths.mjs';
import { join } from 'node:path';
if(process.platform!=='linux'){console.log('Direktstart-Paket wird auf dieser Plattform nicht erzeugt.');process.exit(0);}
const out=join(root,'output/linux');
const frontend = join(root, 'classic/dist');
const projectBuild = existsSync(frontend) || existsSync(join(root, 'classic/src-tauri/Cargo.toml'));
if (projectBuild) await import('./check-licenses.mjs');
const licenses = join(out, 'licenses');
await mkdir(licenses, { recursive: true });
await copyFile(join(root, 'LICENSE'), join(out, 'LICENSE'));
if (projectBuild) {
  await copyFile(join(frontend, 'THIRD-PARTY.txt'), join(licenses, 'THIRD-PARTY.txt'));
}
const fonts = join(root, 'assets/fonts');
for (const name of await readdir(fonts)) {
  if (name.includes('LICENSE') || name.endsWith('-OFL.txt') || name === 'UNICODE-FALLBACKS.json') {
    await copyFile(join(fonts, name), join(licenses, name));
  }
}
const staged=join(out,`.IT-Organizer-Pro-${process.pid}.tmp`);
await copyFile(join(root,'classic/src-tauri/target/release/it-organizer-pro'),staged);
await chmod(staged,0o755);
await rename(staged,join(out,'IT-Organizer-Pro'));
const rpms=await readdir(join(root,'classic/src-tauri/target/release/bundle/rpm'));
for(const rpm of rpms.filter(name=>name.endsWith('.rpm'))){await copyFile(join(root,'classic/src-tauri/target/release/bundle/rpm',rpm),join(out,rpm.replaceAll(' ','-')));}
const classicLauncher = join(out, 'IT-Organizer Classic.desktop');
try {
  await rename(join(out, 'IT-Organizer Pro.desktop'), classicLauncher);
} catch (error) {
  if (error.code !== 'ENOENT') throw error;
}
execFileSync('bash', [
  join(root, 'native/scripts/install-launcher.sh'),
  '--executable', join(out, 'IT-Organizer-Pro'),
  '--classic-icon', join(root, 'classic/src-tauri/icons/128x128.png'),
  '--output', classicLauncher,
], { stdio: 'inherit' });
console.log(`IT-Organizer Classic und RPM bereit: ${out}`);
