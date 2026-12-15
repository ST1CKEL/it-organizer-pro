import './check-licenses.mjs';
import {spawnSync} from 'node:child_process';
import {existsSync} from 'node:fs';
import {homedir} from 'node:os';
import {join} from 'node:path';
const key=process.env.TAURI_SIGNING_PRIVATE_KEY || join(homedir(),'.local/share/it-organizer-release/updater.key');
const env={...process.env};
if(existsSync(key)){env.TAURI_SIGNING_PRIVATE_KEY=key;env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD??='';}
const result=spawnSync('npx',['--no-install','tauri','build','--','--locked'],{stdio:'inherit',env});
process.exit(result.status??1);
