import './check-licenses.mjs';
import { copyAssets, writeNotices } from './copy-assets.mjs';
import { mkdir, copyFile, rm } from 'node:fs/promises';
const out = new URL('../dist/', import.meta.url);
const repository = new URL('../../', import.meta.url);
await rm(out, { recursive: true, force: true });
await mkdir(out, { recursive: true });
await copyFile(new URL('LICENSE', repository), new URL('LICENSE', out));
await writeNotices(out);
for (const name of ['theme.js', 'index.html', 'styles.css', 'icons.js', 'app.js', 'model.js', 'native.js', 'transfers.js', 'features.js','gate.js','save-state.js','import-impact.js','workflows.js','productivity.js']) {
  await copyFile(new URL(`../${name}`, import.meta.url), new URL(name, out));
}
await copyAssets(out);
console.log('Desktop-Oberfläche vorbereitet; kein Webserver erforderlich.');
