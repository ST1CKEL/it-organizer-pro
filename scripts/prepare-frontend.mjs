import { mkdir, copyFile, rm, cp } from 'node:fs/promises';
const out = new URL('../dist/', import.meta.url);
await rm(out, { recursive: true, force: true });
await mkdir(out, { recursive: true });
for (const name of ['LICENSE', 'theme.js', 'index.html', 'styles.css', 'app.js', 'model.js', 'native.js', 'transfers.js', 'features.js','gate.js','save-state.js','import-impact.js','workflows.js','productivity.js']) {
  await copyFile(new URL(`../${name}`, import.meta.url), new URL(name, out));
}
await cp(new URL('../assets/', import.meta.url), new URL('assets/', out), { recursive: true });
console.log('Desktop-Oberfläche vorbereitet; kein Webserver erforderlich.');
