"""Small offline fixtures for the frontend source archive, independent of the host Cargo cache."""

import hashlib
import json
import runpy
import tarfile
import tempfile
import unittest
from pathlib import Path

EXPORT = runpy.run_path(str(Path(__file__).resolve().parents[1] / 'scripts/export-linux-sources.py'))


class SourceExportTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        for name in EXPORT['INPUTS']:
            self.put(name)
        for module in EXPORT['MODULES']:
            self.put('native/frontend/src/' + module + '.rs')
        self.evidence('assets/fonts/LICENSE')
        self.put('assets/fonts/LICENSE')

    def put(self, name, data=b'example'):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        return path

    def evidence(self, name):
        groups = [{'scope': 'shared', 'sha256': {name: ''}}]
        self.put('scripts/artwork-evidence.json', json.dumps({'groups': groups}).encode())

    def test_real_frontend_matches_the_reviewed_inventory(self):
        # The synthetic fixture itself is populated from MODULES. Check the
        # actual checkout as well, before a slow packaging job reaches export.
        files = EXPORT['source_files'](EXPORT['ROOT'])
        self.assertIn('native/frontend/src/main.rs', files)
        self.assertIn('native/frontend/src/rdp_diagnosis.rs', files)
        self.assertIn('native/rdp/RdGatewayMfa.ps1', files)

    def test_only_reviewed_paths_and_reproducible_metadata(self):
        for name in [
            '.env',
            '.cargo/config.toml',
            'native/frontend/src/passwords.json',
            'assets/private.png',
            'native/frontend/target/debug/session',
            'native/output/other',
        ]:
            self.put(name, b'never included')
        files = EXPORT['source_files'](self.root)
        self.assertIn('native/frontend/src/main.rs', files)
        self.assertIn('assets/fonts/LICENSE', files)
        self.assertNotIn(b'never included', files.values())
        first, second = self.root / 'a.tar.gz', self.root / 'b.tar.gz'
        EXPORT['write_archive'](first, files)
        EXPORT['write_archive'](second, dict(reversed(files.items())))
        self.assertEqual(first.read_bytes(), second.read_bytes())
        with self.assertRaises(FileExistsError):
            EXPORT['write_archive'](first, files)
        with tarfile.open(first) as archive:
            prefix = EXPORT['PREFIX'] + '/'
            self.assertEqual(
                set(archive.getnames()), {prefix + name for name in set(files) | {'SHA256SUMS', 'README.md'}}
            )
            for entry in archive:
                self.assertTrue(entry.isfile())
                self.assertEqual((entry.mtime, entry.uid, entry.gid), (0, 0, 0))
            checksums = archive.extractfile(prefix + 'SHA256SUMS').read().decode().splitlines()
            self.assertEqual(len(checksums), len(files) + 1)
            for line in checksums:
                checksum, name = line.split('  ')
                self.assertEqual(checksum, hashlib.sha256(archive.extractfile(prefix + name).read()).hexdigest())

    def test_unreviewed_module_and_escaping_asset_paths(self):
        for name in ('assets/../.env', 'assets//private', 'assets/a\\..\\secret', '/absolute'):
            self.evidence(name)
            with self.assertRaisesRegex(ValueError, 'Invalid asset path'):
                EXPORT['source_files'](self.root)
        self.put('native/frontend/src/local.rs')
        with self.assertRaisesRegex(ValueError, 'Review changed Rust source list'):
            EXPORT['source_files'](self.root)

    def test_expected_source_must_not_be_symlink(self):
        path = self.root / 'native/frontend/src/main.rs'
        path.unlink()
        try:
            path.symlink_to(self.put('outside.txt'))
        except OSError as error:
            self.skipTest(f'Symlink unavailable: {error}')
        with self.assertRaisesRegex(ValueError, 'symlinks'):
            EXPORT['source_files'](self.root)

    def test_both_crate_hashes_must_match_lock(self):
        entries = []
        paths = []
        for name, version in EXPORT['CRATES'].items():
            data = name.encode()
            paths.append(self.put(f'registry/cache/index.crates.io-test/{name}-{version}.crate', data))
            entries.append(
                f'[[package]]\nname="{name}"\nversion="{version}"\nchecksum="{hashlib.sha256(data).hexdigest()}"'
            )
        files = {'native/frontend/Cargo.lock': '\n'.join(entries).encode()}
        EXPORT['add_crates'](files, self.root)
        for path in paths:
            original = path.read_bytes()
            self.assertEqual(files['crates/' + path.name], original)
            path.write_bytes(b'wrong')
            with self.assertRaisesRegex(ValueError, 'checksum mismatch'):
                EXPORT['add_crates'](files, self.root)
            path.write_bytes(original)


if __name__ == '__main__':
    unittest.main()
