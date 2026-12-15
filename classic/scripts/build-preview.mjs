import './check-licenses.mjs';
import { readFile, mkdir, readdir, copyFile, writeFile, rm } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const root = fileURLToPath(new URL('../../', import.meta.url));
const classic = path.join(root, 'classic');
const targets = {
  'x86_64-pc-windows-msvc': { host: 'win32', arch: 'x64', config: 'windows', name: 'windows-x86_64', folder: 'nsis', extension: '.exe' },
  'aarch64-apple-darwin': { host: 'darwin', arch: 'arm64', config: 'macos', name: 'macos-arm64', folder: 'dmg', extension: '.dmg' },
  'x86_64-apple-darwin': { host: 'darwin', arch: 'x64', config: 'macos', name: 'macos-x86_64', folder: 'dmg', extension: '.dmg' },
};
const target = process.argv[2];
const spec = targets[target];
if (!spec || process.platform !== spec.host || process.arch !== spec.arch) {
  throw new Error('Native build required. Run on the matching Windows x64, macOS arm64 or macOS x64 runner with its Rust target as argument.');
}
const configPath = path.join(classic, 'src-tauri', `preview.${spec.config}.json`);
const config = JSON.parse(await readFile(configPath, 'utf8'));
const out = path.join(root, 'output', 'preview', spec.name);
const bundle = path.join(classic, 'src-tauri', 'target', target, 'release', 'bundle');
const env = { ...process.env, CI: 'true' };
// This preview must never pick up a release signing key from the caller's shell.
for (const name of Object.keys(env)) {
  if (name.startsWith('TAURI_SIGNING_') || name.startsWith('APPLE_')) delete env[name];
}
if (spec.host === 'darwin') env.APPLE_SIGNING_IDENTITY = '-';
function run(command, args) {
  const result = spawnSync(command, args, { cwd: root, env, stdio: 'inherit', shell: false });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`${path.basename(command)} failed (${result.status ?? result.signal})`);
}
await rm(out, { recursive: true, force: true });
// Avoid collecting an installer left over from an earlier attempt.
await rm(bundle, { recursive: true, force: true });
run(process.execPath, [path.join(root, 'node_modules', '@tauri-apps', 'cli', 'tauri.js'),
  'build', '--ci', '--target', target, '--config', configPath, '--', '--locked']);
const installers = (await readdir(path.join(bundle, spec.folder))).filter(name => name.endsWith(spec.extension));
if (installers.length !== 1) throw new Error(`Expected one installer, found ${installers.length}`);
await mkdir(out, { recursive: true });
const stem = `IT-Organizer-Pro-${config.version}-${spec.name}`;
await copyFile(path.join(bundle, spec.folder, installers[0]), path.join(out, stem + spec.extension));
if (spec.host === 'darwin') {
  const appName = `${config.productName}.app`;
  run('/usr/bin/codesign', ['--verify', '--deep', '--strict', path.join(bundle, 'macos', appName)]);
  run('/usr/bin/hdiutil', ['verify', path.join(out, stem + '.dmg')]);
  run('/usr/bin/tar', ['-czf', path.join(out, stem + '.app.tar.gz'), '-C', path.join(bundle, 'macos'), appName]);
}
await copyFile(path.join(root, 'docs', 'DESKTOP-PREVIEW.md'), path.join(out, 'HINWEISE.md'));
await writeFile(path.join(out, 'build-info.json'), JSON.stringify({
  version: config.version, target, identifier: config.identifier, experimental: true,
  sourceCommit: process.env.GITHUB_SHA || null, workflowRun: process.env.GITHUB_RUN_ID || null,
  manualPlatformTest: false, osPublisherSignature: spec.host === 'darwin' ? 'ad-hoc; not notarized' : 'unsigned',
  unsupported: ['KI-SSH/MCP', 'OS lock and suspend monitoring', 'automatic updates'],
}, null, 2) + '\n');
const sums = [];
for (const name of (await readdir(out)).sort()) {
  sums.push(`${createHash('sha256').update(await readFile(path.join(out, name))).digest('hex')}  ${name}`);
}
await writeFile(path.join(out, 'SHA256SUMS'), sums.join('\n') + '\n');
console.log(`Experimental desktop artifacts: ${out}`);
