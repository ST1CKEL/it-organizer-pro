"""Check locked desktop and team dependencies and build offline license notices."""

import argparse
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tomllib
import xml.etree.ElementTree as ET
from functools import cache

ROOT = pathlib.Path(__file__).resolve().parents[2]
TARGETS = {
    'linux-x64': ('x86_64-unknown-linux-gnu', 'linux-x64'),
    'windows-x64': ('x86_64-pc-windows-msvc', 'win-x64'),
    'macos-arm64': ('aarch64-apple-darwin', 'osx-arm64'),
    'macos-x64': ('x86_64-apple-darwin', 'osx-x64'),
}
MIT = '''MIT License\nPermission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:\nThe above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.\nTHE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.'''

# These are the reviewed expressions in the locked desktop graph, not a
# general-purpose SPDX parser. New terms must be reviewed before packaging.
EXPRESSIONS = {
    'MIT',
    'Apache-2.0',
    'MIT OR Apache-2.0',
    'Apache-2.0 OR MIT',
    'Unicode-3.0',
    'MIT OR Apache-2.0 OR Zlib',
    'Zlib OR Apache-2.0 OR MIT',
    'MIT OR Zlib OR Apache-2.0',
    'Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT',
    'BSD-3-Clause',
    'Unlicense OR MIT',
    'Zlib',
    'BSL-1.0',
    'BSD-3-Clause OR Apache-2.0',
    'BSD-2-Clause OR Apache-2.0 OR MIT',
    '0BSD OR MIT OR Apache-2.0',
    'Apache-2.0 AND MIT',
    '(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0',
    'ISC',
    '(MIT OR Apache-2.0) AND Unicode-3.0',
    'MPL-2.0',
    'Apache-2.0 OR GPL-2.0-only',
    'MIT OR Apache-2.0 OR LGPL-2.1-or-later',
    'BSD-3-Clause OR MIT OR Apache-2.0',
    'MIT OR Apache-2.0 OR BSD-1-Clause',
}


def check_expression(package, expression):
    normalized = re.sub(r'\s*/\s*', ' OR ', expression.strip())
    if normalized not in EXPRESSIONS:
        raise ValueError(f'{package}: missing or unreviewed license expression {expression!r}')
    return normalized


# No broad GPL/alternative or exception approval. Both original terms and
# the selected branch are pinned per archive in license-evidence.json.
@cache
def evidence():
    return json.loads(pathlib.Path(__file__).with_name('license-evidence.json').read_text(encoding='utf-8'))


def notice_digest(files):
    # All texts are decoded as UTF-8 with universal newlines. File names,
    # embedded copyright notices and NuGet attribution are part of the proof.
    data = json.dumps(files, sort_keys=True, ensure_ascii=True, separators=(',', ':'))
    return hashlib.sha256(data.encode('ascii')).hexdigest()


def reviewed(group, name, version, checksum=None):
    key = f'{name.lower() if group == "nuget" else name}@{version}'
    row = evidence()[group].get(key)
    if not row:
        raise ValueError(f'{group} {key}: no reviewed license evidence. Review the exact release before adding it.')
    pinned, declared, choice, digest = row
    if not pinned or (checksum is not None and pinned != checksum):
        raise ValueError(f'{group} {key}: package checksum differs from license evidence')
    if not re.fullmatch('[a-f0-9]{64}', digest) or (digest == notice_digest({}) and group == 'nuget'):
        raise ValueError(f'{group} {key}: incomplete notice evidence')
    expression = check_expression(key, declared)
    if expression.startswith('(MIT OR Apache-2.0) AND '):
        valid = {base + expression[len('(MIT OR Apache-2.0)') :] for base in ('MIT', 'Apache-2.0')}
    else:
        valid = set(expression.split(' OR '))
    if choice not in valid or choice not in {
        'MIT',
        'BSD-2-Clause',
        'BSD-3-Clause',
        'Apache-2.0',
        'Apache-2.0 AND MIT',
        'Unicode-3.0',
        'MIT AND Unicode-3.0',
        'ISC',
        'Zlib',
        'BSL-1.0',
        'MPL-2.0',
        'Apache-2.0 AND OFL-1.1 AND Ubuntu-font-1.0',
    }:
        raise ValueError(f'{group} {key}: unsupported distribution choice {choice!r}')
    if choice == 'MPL-2.0' and key != 'option-ext@0.2.0':
        raise ValueError(f'{key}: MPL-2.0 requires an explicit source distribution review')
    return declared, choice, digest


def verify_notices(group, name, version, expression, files, checksum=None):
    declared, choice, expected = reviewed(group, name, version, checksum)
    if declared != expression or notice_digest(files) != expected:
        raise ValueError(f'{name} {version}: declared license or notice texts differ from reviewed evidence')
    return choice


def check_locks(native):
    cargo = set()
    nuget = set()
    for folder, app in [('frontend', 'it-organizer-native'), ('migration', 'itop-legacy-import')]:
        lock = tomllib.loads((native / folder / 'Cargo.lock').read_text(encoding='utf-8'))
        roots = [p['name'] for p in lock['package'] if 'source' not in p]
        if roots != [app] or len(lock['package']) < 2:
            raise ValueError(f'{folder}: unreviewed path dependency or incomplete Cargo.lock')
        for package in lock['package']:
            if 'source' not in package:
                continue
            name, version = package['name'], package['version']
            if package['source'] != 'registry+https://github.com/rust-lang/crates.io-index':
                raise ValueError(f'{name}: unreviewed Cargo source')
            reviewed('cargo', name, version, package['checksum'])
            cargo.add((name, version))
    local_projects = {'organizer.backend', 'organizer.team.client', 'organizer.team.protocol', 'organizer.team.service'}
    for folder in ('backend', 'team/client', 'team/service', 'team/protocol', 'team/tests'):
        lock = json.loads((native / folder / 'packages.lock.json').read_text(encoding='utf-8-sig'))
        if not lock['dependencies']:
            raise ValueError(f'{folder}: empty NuGet lock')
        for group in lock['dependencies'].values():
            for name, package in group.items():
                if package['type'] == 'Project' and name.lower() in local_projects:
                    continue
                if package['type'] not in ('Direct', 'Transitive', 'CentralTransitive'):
                    raise ValueError(f'{folder}: unreviewed NuGet dependency {name}')
                version = package['resolved']
                reviewed('nuget', name, version, package['contentHash'] or '')
                nuget.add((name.lower(), version))
    return len(cargo), len(nuget)


def notices(directory, declared=None):
    files = set()
    for path in directory.rglob('*'):
        name = path.name.lower().replace('-', '').replace('_', '')
        if (
            path.is_file()
            and path.suffix.lower() != '.rs'
            and name.startswith(('license', 'licence', 'copying', 'copyright', 'notice', 'thirdparty', 'unlicense'))
        ):
            files.add(path)
    if declared:
        files.add(directory / declared)
    result = {}
    for path in sorted(files):
        if (
            not path.resolve().is_relative_to(directory.resolve())
            or '..' in path.relative_to(directory).parts
            or not path.is_file()
        ):
            raise ValueError(f'{directory.name}: missing or unsafe license file {path.name}')
        content = path.read_text(encoding='utf-8-sig')
        if not content.strip():
            raise ValueError(f'{directory.name}: empty notice {path.name}')
        result[path.relative_to(directory).as_posix()] = content
    return result


def rust_graph(native, target):
    # Cargo.lock also includes optional packages and other OS targets. Never
    # infer which dependencies shipped from what happens to be in the cache.
    cargo = os.environ.get('CARGO_BIN') or shutil.which('cargo') or pathlib.Path.home() / '.cargo/bin/cargo'
    packages = set()
    for project in ('frontend', 'migration'):
        manifest = native / project / 'Cargo.toml'
        graph = subprocess.check_output(
            [
                cargo,
                'tree',
                '--locked',
                '--offline',
                '--target',
                target,
                '--edges',
                'normal,build',
                '--prefix',
                'none',
                '--format',
                '{p}',
                '--manifest-path',
                manifest,
            ],
            encoding='utf-8',
        )
        lines = graph.splitlines()
        if len(lines) < 2:
            raise ValueError(f'{project}: empty dependency graph')
        for line in lines[1:]:
            match = re.fullmatch(r'([\w-]+) v([\w.+-]+)(?: \(proc-macro\))?(?: \(\*\))?', line)
            if not match:
                raise ValueError(f'{project}: unsupported Cargo source or tree entry {line!r}')
            packages.add(match.groups())
    return packages


def verified_toolchain_text(path, name):
    text = path.read_text(encoding='utf-8-sig')
    if not text.strip() or hashlib.sha256(text.encode('utf-8')).hexdigest() != evidence()['toolchain'][name]:
        raise ValueError(
            f'{path}: unreviewed toolchain license text. Check the installed version and upstream notices.'
        )
    return text


def rust_library():
    # libstd and its bundled dependencies are linked into our executables
    # without appearing in either Cargo.lock. Keep rustc's notices verbatim.
    rustc = os.environ.get('RUSTC') or shutil.which('rustc') or pathlib.Path.home() / '.cargo/bin/rustc'
    sysroot = subprocess.check_output([rustc, '--print', 'sysroot'], encoding='utf-8').strip()
    version = subprocess.check_output([rustc, '--version'], encoding='utf-8').strip()
    directory = pathlib.Path(sysroot) / 'share/doc/rust'
    for name in ('COPYRIGHT-library.html', 'COPYRIGHT.html'):
        path = directory / name
        if path.is_file():
            return f'=== Rust Standard Library ({version}) ===\n' + verified_toolchain_text(path, name)
    raise ValueError(f'{version}: missing Rust standard library notices in {directory}')


def rust_notices(packages, cargo_home):
    registries = cargo_home / 'registry/src'
    sections = []
    shared = {'MIT': MIT}
    needed = set()
    for name, version in sorted(packages):
        key = f'{name}-{version}'
        matches = list(registries.glob(f'index.crates.io-*/{key}'))
        if len(matches) != 1:
            raise ValueError(f'{key}: missing or ambiguous crates.io package')
        directory = matches[0]
        manifest = tomllib.loads((directory / 'Cargo.toml').read_text(encoding='utf-8'))['package']
        if (manifest['name'], manifest['version']) != (name, version):
            raise ValueError(f'{key}: Cargo manifest mismatch')
        declared = manifest.get('license-file') or manifest.get('license_file')
        files = notices(directory, declared)
        expression = manifest.get('license', '')
        section = [
            f'=== {name} {version} ===',
            f'License: {expression or declared}',
            f'Source code: https://static.crates.io/crates/{name}/{key}.crate',
        ]
        if manifest.get('authors'):
            section.append('Authors: ' + ', '.join(manifest['authors']))
        if declared:
            raise ValueError(f'{key}: unreviewed file license {declared!r}. Explicit redistribution evidence required.')
        check_expression(key, expression)
        if expression == 'MPL-2.0':
            section.append('The corresponding MPL-2.0 source is available from the source code link above.')
        if name == 'proc-macro2':
            shared['Apache-2.0'] = files['LICENSE-APACHE']
        if name == 'error-code':
            shared['BSL-1.0'] = files['LICENSE']
        if not declared and not any(
            '/' not in f and f.lower().startswith(('license', 'licence', 'copying', 'unlicense')) for f in files
        ):
            if 'Apache-2.0' in expression:
                fallback = 'Apache-2.0'
            elif expression == 'BSL-1.0':
                fallback = expression
            elif key == 'cookie-factory-0.3.3':
                # LICENSES/MIT.txt was omitted from the published archive.
                section += [
                    'Copyright (c) 2017-2023 Geoffroy Couprie',
                    'https://github.com/rust-bakery/cookie-factory/blob/d36b805dbd7dd65f2df947235c5bcc573afe2c76/LICENSES/MIT.txt',
                ]
                fallback = 'MIT'
            elif expression == 'MIT' and (
                manifest.get('repository') == 'https://github.com/madsmtm/objc2' or key == 'dispatch-0.2.0'
            ):
                section += ['Copyright (c) Steven Sheldon']
                fallback = 'MIT'
                print(f'REVIEW {key}: verify Apple SDK and upstream attribution terms', file=sys.stderr)
            else:
                raise ValueError(f'{key}: no license text for {expression}')
            needed.add(fallback)
            section.append(f'Code license: {fallback} (see shared texts below)')
        if name == 'epaint_default_fonts':
            for filename in [
                'OFL.txt',
                'UFL.txt',
                'Hack-Regular.txt',
                'emoji-icon-font-mit-license.txt',
                'egui-icons.txt',
            ]:
                path = directory / 'fonts' / filename
                if not path.is_file() or path.stat().st_size == 0:
                    raise ValueError(f'{key}: missing font notice {filename}')
                files['fonts/' + filename] = path.read_text(encoding='utf-8')
        if name == 'wayland-protocols-plasma':
            print(f'REVIEW {key}: KDE XML inputs include LGPL-2.1-or-later. Check generated bindings.', file=sys.stderr)
            section.append(
                'The MIT selection applies to Rust code. KDE blur.xml is LGPL-2.1-or-later. '
                'See its notice and COPYING.LIB below. The separate Linux frontend source archive '
                'contains the original crate and instructions to rebuild with modified bindings.'
            )
            for path in sorted((directory / 'plasma-wayland-protocols/src/protocols').glob('*.xml')):
                notice = ET.parse(path).findtext('copyright')
                if notice:
                    files[path.name] = notice.strip()
        choice = verify_notices('cargo', name, version, expression, files)
        section.append('License selected for distribution: ' + choice)
        section.extend(f'{path}\n{body}' for path, body in files.items())
        sections.append('\n'.join(section))
    for expression in sorted(needed | {'MIT'}):
        if expression not in shared:
            raise ValueError(f'Missing shared license text for {expression}')
        sections.append(f'=== Shared license text: {expression} ===\n{shared[expression]}')
    return sections


def nuget_notice(directory, name, version):
    specs = list(directory.glob('*.nuspec'))
    if len(specs) != 1:
        raise ValueError(f'{name} {version}: missing or ambiguous NuGet manifest')
    metadata = ET.parse(specs[0]).find('{*}metadata')
    if (
        metadata is None
        or metadata.findtext('{*}id', '').lower() != name.lower()
        or metadata.findtext('{*}version') != version
    ):
        raise ValueError(f'{name} {version}: NuGet manifest mismatch')
    license_node = metadata.find('{*}license')
    if license_node is None or not (license_node.text or '').strip():
        raise ValueError(f'{name} {version}: missing NuGet license declaration')
    value = license_node.text.strip()
    section = [
        f'=== {name} {version} ===',
        f'License: {value}',
        f'Source: https://www.nuget.org/packages/{name}/{version}',
    ]
    for tag in ('authors', 'copyright'):
        text = metadata.findtext('{*}' + tag)
        if text:
            section.append(f'{tag}: {text}')
    if license_node.get('type') == 'file':
        notices(directory, value)
        raise ValueError(
            f'{name} {version}: unreviewed file license {value!r}. Explicit redistribution evidence required.'
        )
    elif license_node.get('type') == 'expression':
        check_expression(name, value)
        files = notices(directory)
        if value == 'MIT':
            if not metadata.findtext('{*}copyright') and not any(f.lower().startswith('license') for f in files):
                raise ValueError(f'{name}: missing MIT attribution')
            section.append('See shared MIT license text.')
        elif not any(f.lower().startswith(('license', 'licence', 'copying')) for f in files):
            raise ValueError(f'{name}: missing license text for {value}')
    else:
        raise ValueError(f'{name}: unknown NuGet license type')
    if name.lower().startswith(
        ('microsoft.netcore.app.runtime.', 'microsoft.aspnetcore.app.runtime.', 'microsoft.netcore.app.host.')
    ):
        filenames = {f.lower().replace('-', '') for f in files}
        if not {'license.txt', 'thirdpartynotices.txt'} <= filenames:
            raise ValueError(f'{name} {version}: missing runtime license or third-party notices')
    stored = directory / '.nupkg.metadata'
    # NuGet contentHash is the restore identity, not a hash of the re-signed ZIP file.
    if not stored.is_file():
        raise ValueError(f'{name} {version}: missing NuGet restore metadata')
    checksum = json.loads(stored.read_text(encoding='utf-8-sig'))['contentHash'] or ''
    choice = verify_notices(
        'nuget', name, version, value, {**files, ':copyright': metadata.findtext('{*}copyright')}, checksum
    )
    section.append('License selected for distribution: ' + choice)
    section.extend(f'{path}\n{body}' for path, body in files.items())
    return '\n'.join(section)


def runtime_versions(assets, runtime):
    versions = set()
    for framework in assets.get('project', {}).get('frameworks', {}).values():
        for item in framework.get('downloadDependencies', []):
            if item['name'].lower() == runtime.lower():
                exact = re.fullmatch(r'\[([\w.+-]+)(?:,\s*\1)?\]', item['version'])
                if not exact:
                    raise ValueError(f'{runtime}: expected an exact runtime version')
                versions.add(exact.group(1))
    if len(versions) > 1:
        raise ValueError(f'{runtime}: multiple versions in publish assets')
    return versions


def download_packages(assets):
    # PackageDownload entries (including RID-specific hosts) are absent from libraries.
    names = {
        item['name']
        for framework in assets['project']['frameworks'].values()
        for item in framework.get('downloadDependencies', [])
    }
    return {(name, version) for name in names for version in runtime_versions(assets, name)}


def resolved_packages(assets, rid):
    return {
        tuple(key.rsplit('/', 1))
        for target, items in assets.get('targets', {}).items()
        if target.endswith('/' + rid)
        for key, meta in items.items()
        if meta['type'] == 'package'
    }


def team_notices(project, nuget):
    rid = 'linux-x64'
    assets = json.loads((project / 'obj/project.assets.json').read_text(encoding='utf-8-sig'))
    if not any(target.endswith('/' + rid) for target in assets['targets']):
        raise ValueError('Missing Linux service publish target. Run dotnet publish first.')
    packages = resolved_packages(assets, rid) | download_packages(assets)
    for name in ('Microsoft.AspNetCore.App.Runtime.', 'Microsoft.NETCore.App.Runtime.'):
        runtime = name + rid
        versions = runtime_versions(assets, runtime)
        if not versions:
            raise ValueError(f'{runtime}: missing from Linux service publish assets')
        packages.update(download_packages(assets))
    return [
        'IT-Organizer Pro: Linux team service third-party license notices (linux-x64)',
        *[nuget_notice(nuget / name.lower() / version, name, version) for name, version in sorted(packages)],
        f'=== Shared license text: MIT ===\n{MIT}',
    ]


def cached_version(nuget, runtime, cli, sdk):
    versions = {d.name for d in (nuget / runtime.lower()).glob('10.*') if d.is_dir()}
    if len(versions) > 1 and cli:
        # A separate staging checkout may not have supplied its assets. Use
        # the selected SDK's pack, never the newest entry in a shared cache.
        version = subprocess.check_output([cli, '--version'], encoding='utf-8').strip()
        props = sdk / 'sdk' / version / 'Microsoft.NETCoreSdk.BundledVersions.props'
        if props.is_file():
            known = ET.parse(props).findall('.//KnownFrameworkReference')
            defaults = {
                ref.get('LatestRuntimeFrameworkVersion')
                for ref in known
                if ref.get('Include') == 'Microsoft.NETCore.App' and ref.get('TargetFramework') == 'net10.0'
            }
            versions.intersection_update(defaults)
    if len(versions) != 1:
        raise ValueError(
            f'{runtime}: missing or ambiguous runtime pack. Set ITOP_PUBLISH_ASSETS to the publish project.assets.json.'
        )
    selected = versions.pop()
    print(f'REVIEW {runtime}: verify inferred version {selected} against the staged publish.', file=sys.stderr)
    return selected


def dotnet_notices(backend, nuget, rid, *, external_windows_runtime=False):
    lock = json.loads((backend / 'packages.lock.json').read_text(encoding='utf-8'))
    packages = {
        (name, meta['resolved'])
        for group in lock['dependencies'].values()
        for name, meta in group.items()
        if meta['type'] != 'Project'
    }
    # Runtime packs for self-contained builds are downloads, not regular lockfile entries.
    runtime = 'Microsoft.NETCore.App.Runtime.' + rid
    dotnet = os.environ.get('DOTNET_ROOT')
    cli = shutil.which(os.environ.get('DOTNET_BIN', 'dotnet'))
    sdk = (
        pathlib.Path(dotnet)
        if dotnet
        else (
            pathlib.Path(cli).resolve().parent if cli else pathlib.Path.home() / '.local/share/it-organizer-dev/dotnet'
        )
    )
    override = os.environ.get('ITOP_PUBLISH_ASSETS')
    source = pathlib.Path(override) if override else backend / 'obj/project.assets.json'
    assets = json.loads(source.read_text(encoding='utf-8-sig')) if override or source.is_file() else {}
    versions = runtime_versions(assets, runtime)
    if external_windows_runtime:
        # The SDK may restore runtime packs even for framework-dependent bundles.
        # Check all restored packages, then report only the apphost and managed dependencies.
        check_project_assets(source)
        host = 'Microsoft.NETCore.App.Host.win-x64'
        if rid != 'win-x64' or runtime_versions(assets, host) != {'10.0.16'}:
            raise ValueError('Expected the verified Windows apphost from the current publish')
        packages.update(resolved_packages(assets, rid))
        packages.add((host, '10.0.16'))
        notices = [nuget_notice(nuget / name.lower() / version, name, version) for name, version in sorted(packages)]
        return [
            'Windows x64: framework-dependent .NET 10 application. The .NET runtime is installed separately.\n'
            'https://github.com/dotnet/core/blob/main/license-information-windows.md',
            *notices,
        ]
    if not versions and override:
        raise ValueError(f'{runtime}: not in ITOP_PUBLISH_ASSETS')
    if versions:
        packages.update(resolved_packages(assets, rid))
        packages.update(download_packages(assets))
    else:
        packages.add((runtime, cached_version(nuget, runtime, cli, sdk)))
    sections = [nuget_notice(nuget / name.lower() / version, name, version) for name, version in sorted(packages)]
    for name in ['LICENSE.txt', 'ThirdPartyNotices.txt']:
        file = sdk / name
        if name == 'LICENSE.txt' and rid == 'win-x64':
            # Windows single-file runtimes have additional terms even when
            # individual NuGet manifests list MIT. Never substitute the Unix SDK license.
            file = pathlib.Path(os.environ.get('ITOP_WINDOWS_DOTNET_LICENSE', file))
            if not file.is_file():
                raise ValueError('Missing Windows .NET license. Set ITOP_WINDOWS_DOTNET_LICENSE for cross-builds.')
            terms = verified_toolchain_text(file, 'windows/LICENSE.txt')
            sections.insert(1, 'Windows .NET runtime · Microsoft .NET Library License (not MIT)\n' + terms)
            print('REVIEW Windows .NET Library License: verify distribution terms before shipping.', file=sys.stderr)
        elif file.is_file():
            sections.append('.NET SDK ' + name + '\n' + verified_toolchain_text(file, name))
        else:
            print(f'REVIEW missing .NET SDK {name}. Runtime pack notices were collected separately.', file=sys.stderr)
    return sections


def desktop_notices(output, nuget, windows_target=None):
    platform = output.parent.parent.name
    if platform == 'IT-Organizer-Pro':
        platform = 'linux-x64'
    if platform not in TARGETS:
        if sys.platform == 'darwin':
            platform = 'macos-arm64' if os.uname().machine == 'arm64' else 'macos-x64'
        else:
            platform = 'windows-x64' if os.name == 'nt' else 'linux-x64'
    target, rid = TARGETS[platform]
    if windows_target:
        if platform != 'windows-x64':
            raise ValueError('Expected Windows output for the Windows target')
        target = windows_target
    cargo = pathlib.Path(os.environ.get('CARGO_HOME', pathlib.Path.home() / '.cargo'))
    sections = [
        f'IT-Organizer Pro: third-party license notices ({platform})\nDesktop dependencies including build tools.'
    ]
    sections.extend(rust_notices(rust_graph(ROOT / 'native', target), cargo))
    sections.append(rust_library())
    sections.extend(dotnet_notices(ROOT / 'native/backend', nuget, rid, external_windows_runtime=bool(windows_target)))
    return sections


def check_project_assets(path):
    """Also check the actual restore, including RID-specific and test-only packages."""
    data = json.loads(path.read_text(encoding='utf-8-sig'))
    for key, package in data['libraries'].items():
        name, version = key.rsplit('/', 1)
        if package['type'] == 'project' and name.lower() in {
            'organizer.backend',
            'organizer.team.client',
            'organizer.team.protocol',
            'organizer.team.service',
        }:
            continue
        if package['type'] != 'package':
            raise ValueError(f'Unexpected project reference: {key}')
        reviewed('nuget', name, version, package['sha512'] or '')
    for name, version in download_packages(data):
        reviewed('nuget', name, version)


def preflight():
    for folder in ('frontend', 'migration'):
        manifest = ROOT / 'native' / folder / 'Cargo.toml'
        if tomllib.loads(manifest.read_text(encoding='utf-8'))['package']['license'] != 'MIT':
            raise ValueError(f'{manifest}: expected MIT for project code')
    subprocess.run([sys.executable, str(ROOT / 'scripts/check-artwork.py'), '--native'], check=True)
    return check_locks(ROOT / 'native')


def collect(output, team_linux=False, windows_target=None):
    nuget = pathlib.Path(os.environ.get('NUGET_PACKAGES', pathlib.Path.home() / '.nuget/packages'))
    if team_linux:
        # The service build stages the SDK notices separately. Check them if
        # present, without duplicating them in the runtime package report.
        for name in ('LICENSE.txt', 'ThirdPartyNotices.txt'):
            staged = output.parent / ('DOTNET-' + name)
            if staged.is_file():
                verified_toolchain_text(staged, name)
        sections = team_notices(ROOT / 'native/team/service', nuget)
    else:
        sections = desktop_notices(output, nuget, windows_target)
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text('\n\n'.join(sections) + '\n', encoding='utf-8')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', nargs='?', type=pathlib.Path)
    parser.add_argument(
        '--check-locks',
        action='store_true',
        help='Check desktop and team locks against evidence, offline and without build caches',
    )
    parser.add_argument('--team-linux', action='store_true', help='Collect the self-contained Linux team service only')
    parser.add_argument('--windows-target', choices=['x86_64-pc-windows-gnu', 'x86_64-pc-windows-msvc'])
    parser.add_argument('--assets', type=pathlib.Path, help='Also verify a restored .NET project.assets.json')
    args = parser.parse_args()
    try:
        if args.assets:
            check_project_assets(args.assets)
        if args.check_locks:
            if args.output or args.team_linux:
                parser.error('--check-locks runs independently of notice generation')
            cargo, nuget = preflight()
            print(
                f'License evidence matched {cargo} locked Cargo and {nuget} locked NuGet package versions. Runtime packs and notice texts are checked at packaging.'
            )
        elif args.output:
            # Also check after restore, which may have added runtime-only entries.
            preflight()
            collect(args.output, args.team_linux, args.windows_target)
        else:
            parser.error('specify an output file or --check-locks')
    except (ValueError, KeyError, OSError, ET.ParseError, subprocess.CalledProcessError) as error:
        parser.error(str(error))
