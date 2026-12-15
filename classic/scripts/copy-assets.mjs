// Only the resources used by Classic. Do not copy unrelated artwork into a release.
import { copyFile, mkdir, readFile, writeFile } from 'node:fs/promises';

export async function copyAssets(out) {
  const source = new URL('../../assets/', import.meta.url);
  const target = new URL('assets/', out);
  const files = [
    'network.svg', 'app-icon/icon-128.png',
    'fonts/Inter.woff2', 'fonts/Inter-LICENSE.txt',
    'fonts/JetBrainsMono.woff2', 'fonts/JetBrainsMono-OFL.txt',
  ];
  for (const file of files) {
    await mkdir(new URL('./', new URL(file, target)), { recursive: true });
    await copyFile(new URL(file, source), new URL(file, target));
  }
}


// Cover the complete locked inventory. This includes tools and optional targets.
// A platform-specific installer can require additional attributions.
export async function writeNotices(out) {
  const repository = new URL('../../', import.meta.url);
  const read = path => readFile(new URL(path, repository), 'utf8');
  const inventory = JSON.parse(await read('classic/licenses.json'));
  const sources = ['classic/THIRD-PARTY.md', 'classic/src-tauri/vendor/glib/COPYRIGHT',
    'classic/src-tauri/vendor/glib/LICENSE', 'classic/src-tauri/vendor/glib/SECURITY-PATCH.md',
    'assets/fonts/Inter-LICENSE.txt', 'assets/fonts/JetBrainsMono-OFL.txt', 'assets/fonts/LICENSE',
    'assets/fonts/SourceCodePro-LICENSE.md', 'assets/fonts/NotoEmoji-OFL.txt', 'assets/fonts/UnicodeFallback-OFL.txt'];
  const texts = await Promise.all(sources.map(async path => path + '\n\n' + await read(path)));
  texts.push('Classic / Web · vollständiger Lockbestand einschließlich Werkzeugen und optionalen Zielen',
    'Paket | lizenzierte Option | Quellarchiv oder Bezugsquelle');
  for (const [key, [, choice]] of Object.entries(inventory.cargo)) {
    const [name, version] = key.split('@');
    const source = name === 'glib' && version === '0.18.5'
      ? 'classic/src-tauri/vendor/glib (lokale Änderungen, siehe oben)'
      : `https://static.crates.io/crates/${name}/${name}-${version}.crate`;
    texts.push(`${key} | ${choice} | ${source}`);
  }
  const packages = JSON.parse(await read('package-lock.json')).packages;
  for (const [key, [, choice]] of Object.entries(inventory.npm)) {
    const location = key.slice(0, key.lastIndexOf('@'));
    texts.push(`${key} | ${choice} | ${packages[location].resolved}`);
  }
  await writeFile(new URL('THIRD-PARTY.txt', out), texts.join('\n\n') + '\n');
}
