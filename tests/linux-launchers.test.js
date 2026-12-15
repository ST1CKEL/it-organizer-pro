import test from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';

test('Projektstarter, installiertes Menü und Classic-Paket wählen die richtige Ausgabe', {
  skip: process.platform !== 'linux',
}, async t => {
  const temp = await mkdtemp(join(tmpdir(), 'itop-launch-'));
  t.after(() => rm(temp, { recursive: true, force: true }));
  const project = join(temp, 'Organizer $ "100%"');
  const menu = join(temp, 'data', 'applications');
  const log = join(temp, 'started');
  const env = { ...process.env, XDG_DATA_HOME: dirname(menu), LAUNCH_LOG: log };
  const run = (binary, args) => execFileSync(binary, args, { cwd: project, env });
  const classicIcon = 'classic/src-tauri/icons/128x128.png';
  for (const file of ['scripts/launch.mjs', 'scripts/app-paths.mjs', 'scripts/install-launcher.mjs',
    'classic/scripts/package-desktop.mjs', classicIcon, 'native/scripts/install-launcher.sh', 'IT-Organizer Pro.desktop',
    'LICENSE', 'assets/fonts/Inter-LICENSE.txt', 'assets/fonts/JetBrainsMono-OFL.txt']) {
    await mkdir(dirname(join(project, file)), { recursive: true });
    await copyFile(new URL('../' + file, import.meta.url), join(project, file));
  }
  async function binary(relative, name) {
    const file = join(project, relative);
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, '#!/bin/sh\necho ' + name + ' > "$LAUNCH_LOG"\n', { mode: 0o755 });
    return file;
  }
  const native = await binary('native/output/linux/IT-Organizer-Pro/IT-Organizer-Pro', 'native');
  const ci = await binary('native/output/linux-x64/IT-Organizer-Pro/IT-Organizer-Pro', 'ci');
  await binary('classic/src-tauri/target/release/it-organizer-pro', 'classic');
  await mkdir(join(project, 'classic/src-tauri/target/release/bundle/rpm'), { recursive: true });
  await mkdir(menu, { recursive: true });
  const oldDefault = join(menu, 'de.it-organizer.pro.desktop');
  await writeFile(oldDefault, '[Desktop Entry]\nName=IT-Organizer Pro\n');
  const rootLauncher = join(project, 'IT-Organizer Pro.desktop');
  const original = await readFile(rootLauncher, 'utf8');

  run('node', ['scripts/launch.mjs', '--tauri']);
  assert.equal((await readFile(log, 'utf8')).trim(), 'classic');
  run('node', ['classic/scripts/package-desktop.mjs']);
  for (const [source, packaged] of [['LICENSE', 'LICENSE'], ['assets/fonts/Inter-LICENSE.txt', 'licenses/Inter-LICENSE.txt'],
    ['assets/fonts/JetBrainsMono-OFL.txt', 'licenses/JetBrainsMono-OFL.txt']]) {
    assert.deepEqual(await readFile(join(project, 'output/linux', packaged)), await readFile(join(project, source)));
  }
  assert.equal(await readFile(rootLauncher, 'utf8'), original);
  run('node', ['scripts/launch.mjs']);
  assert.equal((await readFile(log, 'utf8')).trim(), 'native');
  run('node', ['scripts/install-launcher.mjs']);
  run('node', ['scripts/install-launcher.mjs', '--tauri']);
  const standard = join(menu, 'de.stickelbroeck.itorganizer.native.desktop');
  const classic = join(menu, 'de.it-organizer.classic.desktop');
  const packagedClassic = join(project, 'output/linux/IT-Organizer Classic.desktop');
  assert.match(await readFile(standard, 'utf8'), /Name=IT-Organizer Pro\n/);
  for (const file of [standard, oldDefault, rootLauncher]) {
    const entry = await readFile(file, 'utf8');
    assert.ok(entry.split('\n').includes('StartupWMClass=de.stickelbroeck.itorganizer.native'), file);
    if (file !== rootLauncher) assert.ok(entry.split('\n').includes(`Icon=${join(dirname(native), 'icon.png')}`), file);
  }
  for (const file of [classic, packagedClassic]) {
    const entry = await readFile(file, 'utf8');
    assert.match(entry, /Name=IT-Organizer Classic\n/);
    assert.doesNotMatch(entry, /StartupWMClass=de\.stickelbroeck\.itorganizer\.native/);
    assert.ok(entry.split('\n').includes(`Icon=${join(project, classicIcon)}`), file);
  }
  assert.match(await readFile(oldDefault, 'utf8'), /NoDisplay=true/);

  if (spawnSync('gio', ['version']).status === 0) {
    for (const [file, name] of [[rootLauncher, 'native'], [standard, 'native'], [oldDefault, 'native'],
      [classic, 'classic'], [packagedClassic, 'classic']]) {
      await writeFile(log, '');
      run('gio', ['launch', file]);
      for (let i = 0; i < 100 && !(await readFile(log, 'utf8')).trim(); i++) await delay(20);
      assert.equal((await readFile(log, 'utf8')).trim(), name, file);
    }
  }

  await rm(native);
  run('node', ['scripts/launch.mjs']);
  assert.equal((await readFile(log, 'utf8')).trim(), 'ci');
  await rm(ci);
  const missing = spawnSync('node', ['scripts/install-launcher.mjs'], { cwd: project, env, encoding: 'utf8' });
  assert.equal(missing.status, 1);
  assert.match(missing.stderr, /native Paket fehlt/);
});
