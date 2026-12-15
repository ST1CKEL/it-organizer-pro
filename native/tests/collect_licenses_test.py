"""Offline regression checks for the license generator, without using user caches."""

import contextlib
import hashlib
import importlib.util
import io
import json
import shutil
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

spec = importlib.util.spec_from_file_location(
    'licenses', Path(__file__).resolve().parents[1] / 'scripts/collect-licenses.py'
)
licenses = importlib.util.module_from_spec(spec)
spec.loader.exec_module(licenses)


class LicenseTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.policy = {'nuget': {}, 'cargo': {}}
        evidence = patch.object(licenses, 'evidence', return_value=self.policy)
        evidence.start()
        self.addCleanup(evidence.stop)

    def crate(self, name, expression='license = "MIT"', version='1.0'):
        base = self.root / 'registry/src/index.crates.io-test' / (name + '-' + version)
        base.mkdir(parents=True)
        (base / 'Cargo.toml').write_text(f'[package]\nname="{name}"\nversion="{version}"\n{expression}\n')
        return base

    def nuget(self, name='Example', license='<license type="expression">MIT</license>'):
        base = self.root / name.lower() / '1.0'
        base.mkdir(parents=True)
        (base / '.nupkg.metadata').write_text(json.dumps({'contentHash': 'test-hash'}))
        (base / 'example.nuspec').write_text(
            f'<package xmlns="urn:nuget"><metadata><id>{name}</id><version>1.0</version><copyright>Example Owner</copyright>{license}</metadata></package>'
        )
        return base

    def approve_nuget_fixture(self, base):
        files = licenses.notices(base)
        files[':copyright'] = 'Example Owner'
        self.policy['nuget'][base.parent.name + '@1.0'] = ['test-hash', 'MIT', 'MIT', licenses.notice_digest(files)]

    @patch.object(
        licenses.subprocess,
        'check_output',
        return_value='local v1.0 (/project)\nfoo v1.0 (proc-macro)\nfoo v1.0 (proc-macro) (*)\n',
    )
    def test_graph_uses_target_without_network_and_deduplicates(self, run):
        self.assertEqual(licenses.rust_graph(self.root, 'x86_64-pc-windows-msvc'), {('foo', '1.0')})
        self.assertEqual(run.call_count, 2)
        for arg in ('--offline', '--locked', 'normal,build', 'x86_64-pc-windows-msvc'):
            self.assertIn(arg, run.call_args.args[0])

    def test_standard_library_notices_required(self):
        path = self.root / 'share/doc/rust/COPYRIGHT-library.html'
        path.parent.mkdir(parents=True)
        self.policy['toolchain'] = {
            'COPYRIGHT-library.html': hashlib.sha256(b'standard library notices').hexdigest(),
            'COPYRIGHT.html': hashlib.sha256(b'older toolchain notices').hexdigest(),
        }
        with patch.object(licenses.subprocess, 'check_output', side_effect=[str(self.root), 'rustc test'] * 4):
            with self.assertRaisesRegex(ValueError, 'missing Rust standard'):
                licenses.rust_library()
            (path.parent / 'COPYRIGHT.html').write_text('older toolchain notices')
            self.assertIn('older toolchain notices', licenses.rust_library())
            path.write_text('standard library notices')
            self.assertIn('standard library notices', licenses.rust_library())
            path.write_text('Restricted redistribution')
            with self.assertRaisesRegex(ValueError, 'unreviewed toolchain'):
                licenses.rust_library()

    def test_missing_package_and_text_stop_build(self):
        for error in ('missing or ambiguous', 'no license text'):
            with self.assertRaisesRegex(ValueError, error):
                licenses.rust_notices({('demo', '1.0')}, self.root)
            if error.startswith('missing'):
                self.crate('demo')

    def test_source_links_nested_licenses_and_dual_choice(self):
        base = self.crate('option-ext', 'license = "MPL-2.0"', '0.2.0')
        (base / 'LICENSE').write_text('MPL terms')
        (base / 'data').mkdir()
        (base / 'data' / 'COPYING.LIB').write_text('separate terms')
        (base / 'NOTICES.md').write_text('required attribution')
        other = self.crate('dual', 'license = "Apache-2.0 OR GPL-2.0-only"')
        (other / 'LICENSE-APACHE').write_text('apache text')
        self.policy['cargo']['option-ext@0.2.0'] = [
            'hash',
            'MPL-2.0',
            'MPL-2.0',
            licenses.notice_digest(licenses.notices(base)),
        ]
        self.policy['cargo']['dual@1.0'] = [
            'hash',
            'Apache-2.0 OR GPL-2.0-only',
            'Apache-2.0',
            licenses.notice_digest(licenses.notices(other)),
        ]
        text = '\n'.join(licenses.rust_notices({('dual', '1.0'), ('option-ext', '0.2.0')}, self.root))
        for required in [
            'https://static.crates.io/crates/option-ext/option-ext-0.2.0.crate',
            'separate terms',
            'required attribution',
            'selected for distribution: Apache-2.0',
        ]:
            self.assertIn(required, text)

    def test_review_unfamiliar_terms(self):
        for expression in ['MIT AND GPL-3.0-only', '', 'UNLICENSED', 'LicenseRef-Proprietary']:
            with self.assertRaisesRegex(ValueError, 'unreviewed'):
                licenses.check_expression('example', expression)

    def test_license_paths_cannot_escape_package(self):
        base = self.crate('demo', 'license-file="../other.txt"')
        (base.parent / 'other.txt').write_text('unrelated')
        with self.assertRaisesRegex(ValueError, 'unsafe'):
            licenses.rust_notices({('demo', '1.0')}, self.root)

    def test_nuget_file_and_hyphenated_notice(self):
        base = self.nuget(license='<license type="file">docs/terms.txt</license>')
        with self.assertRaisesRegex(ValueError, 'missing'):
            licenses.nuget_notice(base, 'Example', '1.0')
        (base / 'docs').mkdir()
        (base / 'docs/terms.txt').write_text('actual terms')
        (base / 'THIRD-PARTY-NOTICES.TXT').write_text('nested terms')
        with self.assertRaisesRegex(ValueError, 'unreviewed file license'):
            licenses.nuget_notice(base, 'Example', '1.0')
        self.assertIn('THIRD-PARTY-NOTICES.TXT', licenses.notices(base))

    def test_declared_license_file_is_not_implicit_permission(self):
        for name, field in [('a', 'license-file'), ('b', 'license_file')]:
            base = self.crate(name, field + '="TERMS"')
            (base / 'TERMS').write_text('Proprietary. Redistribution prohibited.')
            with self.assertRaisesRegex(ValueError, 'unreviewed file license'):
                licenses.rust_notices({(name, '1.0')}, self.root)

    def test_renamed_or_modified_license_cannot_inherit_approval(self):
        base = self.nuget()
        notice = base / 'LICENSE'
        notice.write_text(licenses.MIT)
        self.approve_nuget_fixture(base)
        self.assertIn('License selected for distribution: MIT', licenses.nuget_notice(base, 'Example', '1.0'))
        notice.write_text('All rights reserved. Redistribution prohibited.')
        with self.assertRaisesRegex(ValueError, 'notice texts differ'):
            licenses.nuget_notice(base, 'Example', '1.0')
        notice.unlink()
        with self.assertRaisesRegex(ValueError, 'notice texts differ'):
            licenses.nuget_notice(base, 'Example', '1.0')

    def test_new_crate_and_modified_notice_need_review(self):
        base = self.crate('demo')
        notice = base / 'LICENSE'
        notice.write_text(licenses.MIT)
        with self.assertRaisesRegex(ValueError, 'no reviewed'):
            licenses.rust_notices({('demo', '1.0')}, self.root)
        self.policy['cargo']['demo@1.0'] = ['hash', 'MIT', 'MIT', licenses.notice_digest(licenses.notices(base))]
        (base / 'NOTICE').write_text('Internal use only.')
        with self.assertRaisesRegex(ValueError, 'notice texts differ'):
            licenses.rust_notices({('demo', '1.0')}, self.root)

    def test_gpl_branch_and_unapproved_mpl_revision_are_rejected(self):
        self.policy['cargo']['dual@1.0'] = ['hash', 'Apache-2.0 OR GPL-2.0-only', 'GPL-2.0-only', 'a' * 64]
        self.policy['cargo']['option-ext@0.3.0'] = ['hash', 'MPL-2.0', 'MPL-2.0', 'a' * 64]
        with self.assertRaisesRegex(ValueError, 'unsupported distribution choice'):
            licenses.reviewed('cargo', 'dual', '1.0')
        with self.assertRaisesRegex(ValueError, 'source distribution review'):
            licenses.reviewed('cargo', 'option-ext', '0.3.0')

    def test_nuget_missing_declaration_rejected(self):
        base = self.nuget(license='<licenseUrl>https://example.test/</licenseUrl>')
        with self.assertRaisesRegex(ValueError, 'missing NuGet license'):
            licenses.nuget_notice(base, 'Example', '1.0')

    def test_restore_hash_is_required_and_must_match(self):
        base = self.nuget()
        self.approve_nuget_fixture(base)
        metadata = base / '.nupkg.metadata'
        metadata.write_text(json.dumps({'contentHash': 'other package'}))
        with self.assertRaisesRegex(ValueError, 'checksum differs'):
            licenses.nuget_notice(base, 'Example', '1.0')
        metadata.unlink()
        with self.assertRaisesRegex(ValueError, 'missing NuGet restore metadata'):
            licenses.nuget_notice(base, 'Example', '1.0')

    def test_team_service_uses_only_linux_assets_and_requires_both_packs(self):
        names = ['Microsoft.AspNetCore.App.Runtime.linux-x64', 'Microsoft.NETCore.App.Runtime.linux-x64']
        dependencies = []
        for name in names:
            package = self.nuget(name)
            (package / 'LICENSE.TXT').write_text('runtime terms')
            (package / 'THIRD-PARTY-NOTICES.TXT').write_text('runtime notices')
            self.approve_nuget_fixture(package)
            (package.parent / '10.0.99').mkdir()
            dependencies.append({'name': name, 'version': '[1.0, 1.0]'})
        self.approve_nuget_fixture(self.nuget())
        assets = {
            'project': {'frameworks': {'net10.0': {'downloadDependencies': dependencies}}},
            'targets': {
                'net10.0/linux-x64': {'Example/1.0': {'type': 'package'}, 'Local/1.0': {'type': 'project'}},
                'net10.0/win-x64': {'Other/1.0': {'type': 'package'}},
            },
        }
        path = self.root / 'native/team/service/obj/project.assets.json'
        path.parent.mkdir(parents=True)
        path.write_text(json.dumps(assets))
        output = self.root / 'output/licenses/THIRD-PARTY-NOTICES.txt'
        with (
            patch.object(licenses, 'ROOT', self.root),
            patch.dict(licenses.os.environ, {'NUGET_PACKAGES': str(self.root)}),
            patch.object(licenses, 'desktop_notices') as desktop,
        ):
            licenses.collect(output, team_linux=True)
            desktop.assert_not_called()
            text = output.read_text(encoding='utf-8')
            self.assertNotIn('.NET SDK', text)
            self.assertNotIn('Other', text)
            self.assertIn('=== Example 1.0 ===', text)
            for name in names:
                self.assertEqual(text.count('=== ' + name + ' 1.0 ==='), 1)
            dependencies.pop()
            path.write_text(json.dumps(assets))
            with self.assertRaisesRegex(ValueError, 'missing from Linux service'):
                licenses.collect(output, team_linux=True)

    def test_ambiguous_runtime_range_is_not_a_pinned_version(self):
        item = {'name': 'demo', 'version': '[10.0.1, 10.0.2]'}
        assets = {'project': {'frameworks': {'test': {'downloadDependencies': [item]}}}}
        with self.assertRaisesRegex(ValueError, 'exact runtime version'):
            licenses.runtime_versions(assets, 'demo')

    def test_multiple_runtime_packs_select_active_sdk_instead_of_newest(self):
        name = 'Microsoft.NETCore.App.Runtime.osx-x64'
        for version in ('10.0.11', '10.0.13'):
            (self.root / name.lower() / version).mkdir(parents=True)
        with self.assertRaisesRegex(ValueError, 'ambiguous'):
            licenses.cached_version(self.root, name, None, self.root)
        props = self.root / 'sdk/10.0.400/Microsoft.NETCoreSdk.BundledVersions.props'
        props.parent.mkdir(parents=True)
        props.write_text(
            '<Project><KnownFrameworkReference Include="Microsoft.NETCore.App" TargetFramework="net10.0" LatestRuntimeFrameworkVersion="10.0.11"/></Project>'
        )
        with (
            patch.object(licenses.subprocess, 'check_output', return_value='10.0.400'),
            contextlib.redirect_stderr(io.StringIO()),
        ):
            self.assertEqual(licenses.cached_version(self.root, name, 'dotnet', self.root), '10.0.11')

    def test_self_contained_runtime_pack_and_duplicate_target_groups(self):
        self.approve_nuget_fixture(self.nuget())
        runtime = 'Microsoft.NETCore.App.Runtime.win-x64'
        runtime_path = self.nuget(runtime)
        with self.assertRaisesRegex(ValueError, 'missing runtime license'):
            licenses.nuget_notice(runtime_path, runtime, '1.0')
        (runtime_path / 'LICENSE.TXT').write_text('runtime terms')
        (runtime_path / 'THIRD-PARTY-NOTICES.TXT').write_text('runtime third-party terms')
        self.approve_nuget_fixture(runtime_path)
        group = {'Example': {'type': 'Direct', 'resolved': '1.0'}, 'Local': {'type': 'Project'}}
        (self.root / 'packages.lock.json').write_text(json.dumps({'dependencies': {'one': group, 'two': group}}))
        (self.root / 'obj').mkdir()
        framework = {'downloadDependencies': [{'name': runtime, 'version': '[1.0, 1.0]'}]}
        (self.root / 'obj/project.assets.json').write_text(json.dumps({'project': {'frameworks': {'one': framework}}}))
        windows_license = self.root / 'Windows.NET.txt'
        self.policy['toolchain'] = {'windows/LICENSE.txt': hashlib.sha256(b'Windows distribution terms').hexdigest()}
        with (
            patch.dict(
                licenses.os.environ,
                {
                    'DOTNET_ROOT': str(self.root),
                    'ITOP_PUBLISH_ASSETS': str(self.root / 'obj/project.assets.json'),
                    'ITOP_WINDOWS_DOTNET_LICENSE': str(windows_license),
                },
            ),
            contextlib.redirect_stderr(io.StringIO()),
        ):
            with self.assertRaisesRegex(ValueError, 'Missing Windows'):
                licenses.dotnet_notices(self.root, self.root, 'win-x64')
            windows_license.write_text('Unix MIT license')
            with self.assertRaisesRegex(ValueError, 'unreviewed toolchain'):
                licenses.dotnet_notices(self.root, self.root, 'win-x64')
            windows_license.write_text('Windows distribution terms')
            text = '\n'.join(licenses.dotnet_notices(self.root, self.root, 'win-x64'))
        self.assertIn('Windows distribution terms', text)
        self.assertEqual(text.count('=== Example 1.0 ==='), 1)
        self.assertIn(runtime, text)
        self.assertIn('Example Owner', text)
        self.assertNotIn('=== Local', text)


class LockTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        native = licenses.ROOT / 'native'
        for path in [
            native / 'frontend/Cargo.lock',
            native / 'migration/Cargo.lock',
            native / 'backend/packages.lock.json',
            *native.glob('team/*/packages.lock.json'),
        ]:
            dest = self.root / path.relative_to(native)
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, dest)

    def test_actual_lock_graph_without_package_managers(self):
        with patch.object(licenses.subprocess, 'check_output', side_effect=AssertionError):
            cargo, nuget = licenses.check_locks(self.root)
        self.assertGreater(cargo, 0)
        self.assertGreater(nuget, 0)

    def test_reject_replaced_cargo_checksum_and_registry(self):
        path = self.root / 'frontend/Cargo.lock'
        source = path.read_text()
        for change, error in [('checksum = "', 'checksum differs'), ('registry+', 'unreviewed Cargo source')]:
            path.write_text(source.replace(change, change + '0', 1))
            with self.assertRaisesRegex(ValueError, error):
                licenses.check_locks(self.root)

    def test_unreviewed_service_dependency_cannot_be_hidden(self):
        path = self.root / 'team/service/packages.lock.json'
        lock = json.loads(path.read_text())
        for kind in ['Direct', 'Transitive', 'Project']:
            lock['dependencies']['net10.0']['Unknown'] = {'type': kind, 'resolved': '1.0', 'contentHash': 'fake'}
            path.write_text(json.dumps(lock))
            with self.assertRaisesRegex(ValueError, 'unreviewed|no reviewed'):
                licenses.check_locks(self.root)

    def test_reject_changed_nuget_checksum(self):
        path = self.root / 'backend/packages.lock.json'
        lock = json.loads(path.read_text())
        lock['dependencies']['net10.0']['SSH.NET']['contentHash'] = None
        path.write_text(json.dumps(lock))
        with self.assertRaisesRegex(ValueError, 'checksum differs'):
            licenses.check_locks(self.root)


if __name__ == '__main__':
    unittest.main()
