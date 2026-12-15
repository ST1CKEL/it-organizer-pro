import { access, constants } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { resolve } from 'node:path';

export const root = fileURLToPath(new URL('../', import.meta.url));

export async function resolveExecutable(legacy) {
  const windows = process.platform === 'win32';
  const nativePaths = {
    linux: ['linux/IT-Organizer-Pro/IT-Organizer-Pro', 'linux-x64/IT-Organizer-Pro/IT-Organizer-Pro'],
    win32: ['windows-x64/IT-Organizer-Pro/IT-Organizer-Pro.exe'],
    darwin: [`macos-${process.arch}/IT-Organizer Pro.app/Contents/MacOS/IT-Organizer-Pro`],
  };
  const classicPaths = [`classic/src-tauri/target/release/it-organizer-pro${windows ? '.exe' : ''}`];
  if (process.platform === 'linux') classicPaths.unshift('output/linux/IT-Organizer-Pro');
  const candidates = legacy
    ? classicPaths
    : (nativePaths[process.platform] ?? []).map(path => `native/output/${path}`);

  for (const candidate of candidates) {
    const path = resolve(root, candidate);
    try {
      await access(path, constants.X_OK);
      return path;
    } catch (error) {
      if (error.code !== 'ENOENT' && error.code !== 'ENOTDIR') throw error;
    }
  }
}
