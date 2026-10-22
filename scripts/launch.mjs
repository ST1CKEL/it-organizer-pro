import { access } from 'node:fs/promises';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
const root = fileURLToPath(new URL('../', import.meta.url));
const binary = fileURLToPath(new URL(`../src-tauri/target/release/it-organizer-pro${process.platform==='win32'?'.exe':''}`,import.meta.url));
try { await access(binary); } catch {
  console.error('Die Desktop-App ist noch nicht gebaut. Zuerst npm install und npm run build ausführen.');
  process.exit(1);
}
const child = spawn(binary, [], { cwd:root, stdio:'inherit' });
child.on('error',error=>{console.error(`App-Start fehlgeschlagen: ${error.message}`);process.exitCode=1;});
child.on('exit',code=>{process.exitCode=code??1;});
