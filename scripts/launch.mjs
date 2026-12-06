import { spawn } from 'node:child_process';
import { resolveExecutable, root } from './app-paths.mjs';

const legacy = process.argv.includes('--tauri');
const executable = await resolveExecutable(legacy);
if (!executable) {
  console.error(legacy
    ? 'IT-Organizer Classic fehlt. Die Tauri-Ausgabe mit npm run build erstellen.'
    : 'Das native Paket fehlt. Build und Paketpfade stehen in native/README.md. Unter Linux: bash native/scripts/build-linux.sh');
  process.exitCode = 1;
} else {
  const child = spawn(executable, [], { cwd: root, stdio: 'inherit' });
  child.on('error', error => { console.error(error.message); process.exitCode = 1; });
  child.on('exit', (code, signal) => { process.exitCode = code ?? (signal ? 1 : 0); });
}
