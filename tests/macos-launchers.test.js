import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFile, mkdir, mkdtemp, realpath, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';

for (const arch of ['arm64', 'x64']) {
  test(`macOS-Starter wählt den expliziten, aktuellen oder lokalen Build für ${arch}`, {
    skip: process.platform === 'win32',
  }, async t => {
    const home = await realpath(await mkdtemp(join(tmpdir(), 'itop-macos-')));
    t.after(() => rm(home, { recursive: true, force: true }));
    const project = join(home, 'Testprojekt mit Leerzeichen');
    const tools = join(home, 'bin');
    const builds = join(home, 'Library/Developer/IT-Organizer-Pro/builds');
    const app = `macos-${arch}/IT-Organizer Pro.app/Contents/MacOS/IT-Organizer-Pro`;
    const current = join(builds, 'abc1234', app);
    const fallback = join(project, 'native/output', app);
    const custom = join(home, 'Eigene Ausgabe $');
    const classic = join(project, 'classic/src-tauri/target/release/it-organizer-pro');
    const data = join(home, 'Testdaten');

    await mkdir(join(project, 'scripts'), { recursive: true });
    for (const file of ['scripts/launch.mjs', 'scripts/app-paths.mjs']) {
      await copyFile(new URL('../' + file, import.meta.url), join(project, file));
    }
    // Exercise both macOS architectures on the Linux CI host, only in the child process.
    await writeFile(join(project, 'mac.mjs'), `
      Object.defineProperty(process, 'platform', { value: 'darwin' });
      Object.defineProperty(process, 'arch', { value: '${arch}' });
    `);
    async function binary(file, body = 'echo "$0"; echo "$ITOP_DATA_DIR"') {
      await mkdir(dirname(file), { recursive: true });
      await writeFile(file, '#!/bin/sh\n' + body + '\n', { mode: 0o755 });
    }
    await binary(join(tools, 'git'), '[ "$*" = "rev-parse --short HEAD" ] && echo abc1234');
    await binary(join(builds, 'deadbee', app));
    await binary(current);
    await binary(fallback);
    await binary(join(custom, app));
    await binary(classic);

    function launch(output = '', ...args) {
      return spawnSync(process.execPath, ['--import', './mac.mjs', 'scripts/launch.mjs', ...args], {
        cwd: project, encoding: 'utf8',
        env: { HOME: home, PATH: tools, ITOP_OUTPUT_ROOT: output, ITOP_DATA_DIR: data },
      });
    }
    function started(result, expected) {
      assert.equal(result.status, 0, result.stderr);
      assert.equal(result.stdout, `${expected}\n${data}\n`);
    }
    function missing(result) {
      assert.equal(result.status, 1);
      assert.match(result.stderr, /native\/scripts\/build-macos\.sh/);
      assert.equal(result.stdout, '');
    }
    started(launch(custom), join(custom, app));
    missing(launch(join(home, 'fehlt')));
    started(launch(custom, '--tauri'), classic);
    started(launch(), current);
    await rm(current);
    started(launch(), fallback);
    await rm(join(tools, 'git'));
    started(launch(), fallback);
    await rm(fallback);
    missing(launch());
  });
}
