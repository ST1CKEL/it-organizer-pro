import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const script = fileURLToPath(new URL('../../scripts/check-classic-licenses.py', import.meta.url));
const check = spawnSync(process.platform === 'win32' ? 'python' : 'python3', [script], { stdio: 'inherit' });
if (check.error) throw check.error;
if (check.status !== 0) process.exit(check.status || 1);
