import { spawnSync } from 'node:child_process';
import { access, constants } from 'node:fs/promises';
import { homedir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { resolve } from 'node:path';

export const root = fileURLToPath(new URL('../', import.meta.url));

function macOSPackages() {
  const executable = `macos-${process.arch}/IT-Organizer Pro.app/Contents/MacOS/IT-Organizer-Pro`;
  if (process.env.ITOP_OUTPUT_ROOT) return [resolve(process.env.ITOP_OUTPUT_ROOT, executable)];

  // Match build-macos.sh. A packaged checkout without Git can still use native/output.
  const paths = [resolve(root, 'native/output', executable)];
  const git = spawnSync('git', ['rev-parse', '--short', 'HEAD'], { cwd: root, encoding: 'utf8' });
  if (git.status === 0 && /^[0-9a-f]+$/.test(git.stdout.trim())) {
    paths.unshift(resolve(homedir(), 'Library/Developer/IT-Organizer-Pro/builds', git.stdout.trim(), executable));
  }
  return paths;
}

function executablePaths(legacy) {
  if (legacy) {
    const suffix = process.platform === 'win32' ? '.exe' : '';
    const paths = [`classic/src-tauri/target/release/it-organizer-pro${suffix}`];
    if (process.platform === 'linux') paths.unshift('output/linux/IT-Organizer-Pro');
    return paths;
  }
  if (process.platform === 'darwin') return macOSPackages();
  const nativePaths = {
    linux: ['linux/IT-Organizer-Pro/IT-Organizer-Pro', 'linux-x64/IT-Organizer-Pro/IT-Organizer-Pro'],
    win32: ['windows-x64/IT-Organizer-Pro/IT-Organizer-Pro.exe'],
  };
  return (nativePaths[process.platform] ?? []).map(path => `native/output/${path}`);
}

export async function resolveExecutable(legacy) {
  for (const candidate of executablePaths(legacy)) {
    const path = resolve(root, candidate);
    try {
      await access(path, constants.X_OK);
      return path;
    } catch (error) {
      if (error.code !== 'ENOENT' && error.code !== 'ENOTDIR') throw error;
    }
  }
}
