// Syntax check for every JavaScript file of the project, so new files are covered automatically.
import { spawnSync } from 'node:child_process';
import { readdir } from 'node:fs/promises';
import { join, relative } from 'node:path';
import { root } from './app-paths.mjs';

const folders = ['classic', 'classic/scripts', 'classic/tests', 'classic/tests/fixtures', 'scripts', 'tests'];
const files = [];
for (const folder of folders) {
  for (const entry of await readdir(join(root, folder), { withFileTypes: true })) {
    if (entry.isFile() && /\.(?:js|mjs)$/.test(entry.name)) files.push(join(root, folder, entry.name));
  }
}
let failed = 0;
for (const file of files.sort()) {
  const result = spawnSync(process.execPath, ['--check', file], { stdio: 'inherit' });
  if (result.status !== 0) failed++;
}
console.log(`${files.length - failed} von ${files.length} JavaScript-Dateien syntaktisch gültig.`);
if (failed) process.exitCode = 1;
