import { execFileSync } from 'node:child_process';
import { join } from 'node:path';
import { resolveExecutable, root } from './app-paths.mjs';

if (process.platform !== 'linux') {
  console.error('Die Menüinstallation ist für Linux vorgesehen.');
  process.exit(1);
}
const classic = process.argv.includes('--tauri');
const executable = await resolveExecutable(classic);
if (!executable) {
  console.error(classic
    ? 'IT-Organizer Classic fehlt. Die Tauri-Ausgabe mit npm run build erstellen.'
    : 'Das native Paket fehlt. Zuerst bash native/scripts/build-linux.sh ausführen.');
  process.exit(1);
}
const args = [join(root, 'native/scripts/install-launcher.sh'), '--executable', executable];
if (classic) args.push('--classic-icon', join(root, 'classic/src-tauri/icons/128x128.png'));
execFileSync('bash', args, { stdio: 'inherit' });
