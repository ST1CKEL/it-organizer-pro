import test from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { copyFile, cp, mkdir, mkdtemp, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join, posix } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const text = path => readFile(join(root, path), 'utf8');

async function copyGate(project) {
  const dockerfile = await text('classic/deploy/Dockerfile.web');
  const stage = dockerfile.split('RUN python3 scripts/check-classic-licenses.py')[0];
  assert.ok(stage.length < dockerfile.indexOf('RUN cargo build'));
  const context = (await text('classic/deploy/Dockerfile.web.dockerignore')).split(/\r?\n/)
    .filter(rule => rule && !rule.startsWith('#'));
  assert.equal(context[0], '**');
  assert.ok(!context.some(rule => rule.startsWith('!classic/web/public')));
  assert.doesNotMatch(dockerfile, /^COPY classic\/web\/public/m);
  assert.match(dockerfile, /^RUN node classic\/scripts\/prepare-web\.mjs$/m);
  assert.match(dockerfile, /^COPY --from=build \/build\/classic\/web\/public \/app\/public$/m);
  for (const [, paths, dest] of stage.matchAll(/^COPY (.+) (\S+)\s*$/gm)) {
    for (const path of paths.split(' ')) {
      assert.ok(context.includes('!' + path) || context.includes('!' + path + '/**'), path);
      assert.match(path, /^(?:classic\/|assets$|LICENSE$|package(?:-lock)?\.json$|scripts\/(?:check-(?:classic-licenses|artwork)\.py|artwork-evidence\.json)$)/);
      assert.ok(!path.includes('..') && !dest.includes('..'));
      const target = dest.endsWith('/') ? posix.join(dest, posix.basename(path)) : dest;
      assert.equal(posix.normalize(target), path);
      await cp(join(root, path), join(project, target), { recursive: true });
    }
  }
  return context;
}

test('Classic-Web und Desktop geben die Originalhinweise mit', async t => {
  const project = await mkdtemp(join(tmpdir(), 'classic-notices-'));
  t.after(() => rm(project, { recursive: true, force: true }));
  const context = await copyGate(project);
  const fonts = (await readdir(join(root, 'assets/fonts')))
    .filter(name => name.includes('LICENSE') || name.endsWith('-OFL.txt'));
  const modules = context.filter(rule => /^!classic\/[\w.-]+\.(js|css|html)$/.test(rule));
  for (const file of [
    'classic/THIRD-PARTY.md', 'classic/scripts/prepare-frontend.mjs', 'classic/scripts/prepare-web.mjs',
    'classic/scripts/package-desktop.mjs', 'scripts/app-paths.mjs', 'native/scripts/install-launcher.sh',
    'classic/scripts/copy-assets.mjs', 'classic/scripts/check-licenses.mjs', ...modules.map(rule => rule.slice(1)),
  ]) {
    await mkdir(dirname(join(project, file)), { recursive: true });
    await copyFile(join(root, file), join(project, file));
  }
  const run = name => execFileSync(process.execPath, ['classic/scripts/' + name + '.mjs'], { cwd: project });
  const output = path => readFile(join(project, path), 'utf8');
  const web = 'classic/web/public';
  await mkdir(join(project, web, 'assets'), {recursive: true});
  await writeFile(join(project, web, 'assets/old-logo.png'), 'old');
  await writeFile(join(project, web, 'backup.txt'), 'old');
  run('prepare-web');
  assert.deepEqual((await readdir(join(project, web))).sort(),
    ['assets', 'LICENSE', 'THIRD-PARTY.txt', ...modules.map(rule => posix.basename(rule))].sort());
  assert.match(await output(web + '/index.html'), /src="theme.js"/);
  run('prepare-frontend');
  for (const folder of ['classic/web/public', 'classic/dist']) {
    assert.equal(await output(folder + '/LICENSE'), await text('LICENSE'));
    assert.equal(await output(folder + '/assets/fonts/Inter-LICENSE.txt'), await text('assets/fonts/Inter-LICENSE.txt'));
    assert.deepEqual((await readdir(join(project, folder, 'assets'))).sort(), ['app-icon', 'fonts', 'network.svg']);
    assert.deepEqual(await readdir(join(project, folder, 'assets/app-icon')), ['icon-128.png']);
    assert.deepEqual((await readdir(join(project, folder, 'assets/fonts'))).sort(),
      ['Inter-LICENSE.txt', 'Inter.woff2', 'JetBrainsMono-OFL.txt', 'JetBrainsMono.woff2']);
    assert.deepEqual(await readFile(join(project, folder, 'assets/app-icon/icon-128.png')),
      await readFile(join(root, 'assets/app-icon/icon-128.png')));
  }
  const notices = await output('classic/dist/THIRD-PARTY.txt');
  assert.equal(await output(web + '/THIRD-PARTY.txt'), notices);
  const approved = JSON.parse(await text('classic/licenses.json'));
  for (const [key, [, choice]] of Object.entries({...approved.cargo, ...approved.npm})) {
    assert.ok(notices.includes(`${key} | ${choice} | `), key);
  }
  assert.ok(notices.includes('https://static.crates.io/crates/option-ext/option-ext-0.2.0.crate'));
  assert.ok(notices.includes('classic/src-tauri/vendor/glib (lokale Änderungen'));
  for (const file of ['classic/src-tauri/vendor/glib/COPYRIGHT', 'classic/src-tauri/vendor/glib/LICENSE',
    ...fonts.filter(name => name !== 'LICENSE-METAINFO').map(name => 'assets/fonts/' + name)]) {
    assert.ok(notices.includes(await text(file)), file);
  }
  assert.match(notices, /Copyright \(c\) 2020 Igor Aleksanov/);
  const config = JSON.parse(await text('classic/src-tauri/tauri.conf.json'));
  assert.equal(config.bundle.resources['../dist/THIRD-PARTY.txt'], 'licenses/THIRD-PARTY.txt');
  if (process.platform === 'linux') {
    const release = join(project, 'classic/src-tauri/target/release');
    await mkdir(join(release, 'bundle/rpm'), { recursive: true });
    await writeFile(join(release, 'it-organizer-pro'), 'fixture');
    run('package-desktop');
    assert.equal(await output('output/linux/licenses/THIRD-PARTY.txt'), notices);
    await rm(join(project, 'classic/dist'), {recursive: true});
    const incomplete = spawnSync(process.execPath, ['classic/scripts/package-desktop.mjs'], {cwd: project});
    assert.notEqual(incomplete.status, 0);
    assert.match(incomplete.stderr.toString(), /THIRD-PARTY\.txt/);
  }
  await rm(join(project, 'classic/src-tauri/vendor/glib/LICENSE'));
  const missing = spawnSync(process.execPath, ['classic/scripts/prepare-frontend.mjs'], { cwd: project });
  assert.notEqual(missing.status, 0);
  assert.match(missing.stderr.toString(), /vendor\/glib/);
});

test('Lizenzprüfung sperrt geänderte Pakete, unbekannte Lizenzen und geänderte Freigaben vor dem Build', async t => {
  const project = await mkdtemp(join(tmpdir(), 'classic-policy-'));
  t.after(() => rm(project, { recursive: true, force: true }));
  await copyGate(project);
  const verify = () => spawnSync(process.platform === 'win32' ? 'python' : 'python3',
    ['scripts/check-classic-licenses.py'], { cwd: project, encoding: 'utf8' });
  const initial = verify();
  assert.equal(initial.status, 0, initial.stderr);
  const extra = join(project, 'assets/unknown-logo.png');
  await writeFile(extra, 'unreviewed');
  assert.notEqual(verify().status, 0);
  await rm(extra);
  for (const path of ['package-lock.json', 'classic/web/Cargo.lock', 'classic/src-tauri/Cargo.toml',
    'classic/src-tauri/vendor/glib/COPYRIGHT']) {
    const original = await text(path);
    await writeFile(join(project, path), original + '\n');
    assert.notEqual(verify().status, 0, path);
    await writeFile(join(project, path), original);
  }
  const policy = JSON.parse(await text('classic/licenses.json'));
  assert.deepEqual(policy.cargo['self_cell@1.3.0'], ['Apache-2.0 OR GPL-2.0-only', 'Apache-2.0']);
  assert.deepEqual(policy.cargo['unicode-ident@1.0.27'],
    ['(MIT OR Apache-2.0) AND Unicode-3.0', 'MIT AND Unicode-3.0']);
  for (const license of ['Proprietary', 'MIT OR Unknown', 'GPL-2.0-only', '']) {
    policy.cargo['self_cell@1.3.0'] = [license, license];
    await writeFile(join(project, 'classic/licenses.json'), JSON.stringify(policy));
    assert.notEqual(verify().status, 0, license);
  }
});

test('Website verlinkt die mitgelieferte Inter-Lizenz', async () => {
  assert.match(await text('pages/index.html'), /href="assets\/Inter-LICENSE\.txt"/);
  assert.equal(await text('pages/assets/Inter-LICENSE.txt'), await text('assets/fonts/Inter-LICENSE.txt'));
});
