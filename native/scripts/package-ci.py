"""Package native runners' binaries; never include user data or signing keys."""

import argparse
import json
import os
import pathlib
import plistlib
import shutil
import subprocess
import sys
import zipfile
from xml.etree import ElementTree

# The CI single-file publish leaves only these optional symbols alongside the executable.
DEBUG_SYMBOLS = {'Organizer.Backend.pdb', 'Organizer.Team.Client.pdb', 'Organizer.Team.Protocol.pdb'}
MAC_TOUCH_ID = 'libitop-touch-id.dylib'
# The RDP audit below separately checks which of these DLLs the worker actually imports.
WINDOWS_RDP_DLLS = {
    'libfreerdp3.dll',
    'libfreerdp-client3.dll',
    'libwinpr3.dll',
    'libcrypto-3-x64.dll',
    'libssl-3-x64.dll',
    'libwinpthread-1.dll',
}

root = pathlib.Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser()
parser.add_argument('platform', choices=('linux-x64', 'windows-x64', 'macos-arm64', 'macos-x64'))
parser.add_argument('--output-root', type=pathlib.Path, default=root / 'native/output')
parser.add_argument('--publish-dir', type=pathlib.Path, default=root / 'native/output/publish')
parser.add_argument('--rust-root', type=pathlib.Path, default=root)
parser.add_argument('--cargo-home', type=pathlib.Path)
parser.add_argument('--windows-gnu', action='store_true', help='Use the x86_64-pc-windows-gnu Rust artifacts')
parser.add_argument('--macos-portable-rdp', action='store_true', help='Require the self-contained macOS RDP worker')
parser.add_argument('--code-commit')
parser.add_argument(
    '--stable-candidate', action='store_true', help='Mark this build as a candidate for the stable release channel.'
)
args = parser.parse_args()
platform = args.platform
windows = platform.startswith('windows')
mac = platform.startswith('macos')
# native/version.txt is the release version; Linux may carry its own patch release.
version = (
    (root / 'native/linux-version.txt' if platform.startswith('linux') else root / 'native/version.txt')
    .read_text()
    .strip()
)
suffix = '.exe' if windows else ''
if args.publish_dir.is_symlink() or not args.publish_dir.is_dir():
    parser.error('Expected a regular publish directory.')
published = {}
for path in args.publish_dir.iterdir():
    if path.is_symlink() or not path.is_file():
        parser.error(f'Expected a regular file in the publish directory: {path.name!r}')
    published[path.name] = path
embedded_rdp = ('itop-rdp' + suffix) in published
if args.windows_gnu and not (windows and embedded_rdp):
    parser.error('The MinGW build requires the Windows RDP package with its runtime notices.')
if args.macos_portable_rdp and not (mac and embedded_rdp):
    parser.error('Portable macOS RDP requires a macOS package with itop-rdp.')
if embedded_rdp and args.stable_candidate and not (windows or args.macos_portable_rdp):
    parser.error('This preview module is outside the stable updater file list.')
required = {'Organizer.Backend' + suffix}
if mac:
    required.update({'itop-session-watch', 'itop-device-key', MAC_TOUCH_ID})
    if args.macos_portable_rdp:
        required.add('RDP-NOTICES.txt')
if embedded_rdp:
    required.add('itop-rdp' + suffix)
    if windows:
        required.update({'RDP-NOTICES.txt', 'libfreerdp3.dll', 'libwinpr3.dll'})
allowed = required | WINDOWS_RDP_DLLS if windows and embedded_rdp else required
missing = required - published.keys()
unexpected = published.keys() - allowed - DEBUG_SYMBOLS
if unexpected:
    parser.error(f'Unexpected publish files: {sorted(unexpected)}')
if windows and embedded_rdp:
    missing |= WINDOWS_RDP_DLLS - published.keys()
if missing:
    parser.error(f'Missing required publish files: {sorted(missing)}')
out = args.output_root / platform
if out.exists() and any(out.iterdir()):
    parser.error('Package output is not empty. Choose a fresh --output-root; existing files may contain local data.')
windows_target = 'x86_64-pc-windows-gnu' if args.windows_gnu else 'x86_64-pc-windows-msvc'
rust_output = f'{windows_target}/release' if windows else 'release'
rust_binaries = [
    args.rust_root / f'native/frontend/target/{rust_output}/it-organizer-native{suffix}',
    args.rust_root / f'native/migration/target/{rust_output}/itop-legacy-import{suffix}',
    args.rust_root / f'native/migration/target/{rust_output}/itop-key-export{suffix}',
    args.rust_root / f'native/migration/target/{rust_output}/itop-team-crypto{suffix}',
]
if any(
    marker in rust_binaries[0].read_bytes()
    for marker in [
        b'ITOP_UI_CLIPBOARD_TEST',
        b'ui-test-passphrase-only',
        b'ITOP_UI_TEAM_CONFIG',
        b'ITOP_UI_COMPARISON_CONFIG',
        b'ITOP_UI_LARGE_RPC_REPORT',
        b'ITOP_UI_SYSTEM_THEME_CONFIG',
    ]
):
    parser.error('UI-test frontend must never be distributed.')
if windows:
    subprocess.run(
        [sys.executable, str(root / 'native/scripts/check-windows-runtime.py'), *map(str, rust_binaries)], check=True
    )
out.mkdir(parents=True, exist_ok=True)
app = out / 'IT-Organizer Pro.app' if mac else out / 'IT-Organizer-Pro'
binaries = app / 'Contents/MacOS' if mac else app
binaries.mkdir(parents=True, exist_ok=True)
for name in sorted(allowed & published.keys()):
    if mac and name in {'RDP-NOTICES.txt', MAC_TOUCH_ID}:
        continue  # Installed under Resources or Frameworks below.
    shutil.copy2(published[name], binaries / name)
if windows:
    subprocess.run(
        [
            sys.executable,
            str(root / 'native/scripts/check-windows-bundle.py'),
            str(binaries / 'Organizer.Backend.exe'),
            version,
        ],
        check=True,
    )


def audit_rdp(*options):
    audit = [
        sys.executable,
        str(root / 'native/rdp/check_distribution.py'),
        *options,
        str(binaries / ('itop-rdp' + suffix)),
    ]
    result = subprocess.run(audit, text=True, capture_output=True)
    if result.returncode:
        parser.error('RDP distribution check failed.\n' + result.stdout + result.stderr)
    (out / 'RDP-BUILD.json').write_text(result.stdout, encoding='utf-8')


if embedded_rdp and (windows or platform == 'linux-x64'):
    audit_rdp()
for source, name in zip(
    rust_binaries, ['IT-Organizer-Pro', 'itop-legacy-import', 'itop-key-export', 'itop-team-crypto']
):
    shutil.copy2(source, binaries / (name + suffix))
if not windows and not mac:
    shutil.copy2(root / 'assets/app-icon/icon-256.png', binaries / 'icon.png')
    shutil.copy2(root / 'native/scripts/install-launcher.sh', binaries / 'install-launcher.sh')
shutil.copy2(root / 'native/README.md', out / 'LIESMICH.md')
if args.stable_candidate:
    # Stable packages omit the separate manuals. Link to the corresponding source tag.
    readme = out / 'LIESMICH.md'
    text = readme.read_text(encoding='utf-8')
    url = f'https://github.com/ST1CKEL/it-organizer-pro/blob/v{version}/native/'
    for guide in (
        'rdp/README.md',
        'rdp/IMPORT.md',
        'TEAM-MCP.md',
        'PASSWORTMANAGER.md',
        'team/README.md',
        'VALIDATION.md',
        'MANUAL-ACCEPTANCE.md',
    ):
        text = text.replace(f']({guide}', f']({url}{guide}')
    readme.write_text(text, encoding='utf-8')
if not args.stable_candidate:
    if platform.startswith('linux'):
        shutil.copy2(root / 'native/linux/de.stickelbroeck.it-organizer.unlock.policy', out)
    for guide in [
        'PASSWORTMANAGER.md',
        'TEAM-MCP.md',
        'rdp/README.md',
        'rdp/IMPORT.md',
        'rdp/PROVENANCE.md',
        'team/README.md',
    ]:
        (out / guide).parent.mkdir(parents=True, exist_ok=True)
        content = (root / 'native' / guide).read_text(encoding='utf-8')
        (out / guide).write_text(content.replace('](../README.md#', '](../LIESMICH.md#'), encoding='utf-8')
shutil.copy2(root / 'LICENSE', out / 'LICENSE')
# Installed Windows updaters require the exact file list in WindowsUpdatePackage.Members.
if not (windows and args.stable_candidate):
    for name in ['MANUAL-ACCEPTANCE.md', 'VALIDATION.md']:
        shutil.copy2(root / 'native' / name, out / name)
    shutil.copy2(root / 'docs/NATIVE-1.1.0-TESTLAB.md', out / 'TESTLAB.md')
    validation = out / 'VALIDATION.md'
    validation.write_text(validation.read_text().replace('../docs/NATIVE-1.1.0-TESTLAB.md', 'TESTLAB.md'))
licenses = out / 'licenses'
licenses.mkdir(exist_ok=True)
for name in ['LICENSE', 'SourceCodePro-LICENSE.md', 'UnicodeFallback-OFL.txt', 'NotoEmoji-OFL.txt']:
    shutil.copy2(root / 'assets/fonts' / name, licenses / name)
license_env = dict(os.environ)
if args.cargo_home:
    license_env['CARGO_HOME'] = str(args.cargo_home)
subprocess.run(
    [
        sys.executable,
        str(root / 'native/scripts/collect-licenses.py'),
        str(licenses / 'THIRD-PARTY-NOTICES.txt'),
        *(['--windows-target', windows_target] if windows else []),
    ],
    check=True,
    env=license_env,
)
if mac:
    touch_id = app / 'Contents/Frameworks' / MAC_TOUCH_ID
    touch_id.parent.mkdir()
    shutil.copy2(published[MAC_TOUCH_ID], touch_id)
    if args.macos_portable_rdp:
        shutil.copy2(published['RDP-NOTICES.txt'], licenses)
    resources = app / 'Contents/Resources'
    resources.mkdir(exist_ok=True)
    shutil.copy2(root / 'LICENSE', resources / 'LICENSE')
    shutil.copytree(licenses, resources / 'licenses')
    shutil.copy2(root / 'assets/app-icon/it-organizer.icns', resources / 'icon.icns')
    minimum_macos = ElementTree.parse(root / 'native/backend/Organizer.Backend.csproj').findtext(
        './/MacMinimumSystemVersion'
    )
    if not minimum_macos:
        parser.error('MacMinimumSystemVersion is required for the macOS bundle.')
    with (app / 'Contents/Info.plist').open('wb') as stream:
        plistlib.dump(
            dict(
                CFBundleExecutable='IT-Organizer-Pro',
                CFBundleIdentifier='de.stickelbroeck.itorganizer.native',
                CFBundleName='IT-Organizer Pro',
                CFBundleVersion=version,
                CFBundleShortVersionString=version,
                CFBundlePackageType='APPL',
                CFBundleIconFile='icon.icns',
                NSHighResolutionCapable=True,
                LSMinimumSystemVersion=minimum_macos,
            ),
            stream,
        )
    # Signing the main executable also seals its bundle. Sign all nested code first,
    # then sign the bundle (and its main executable) once, independently of directory order.
    subprocess.run(['codesign', '--force', '--sign', '-', str(touch_id)], check=True)
    for file in sorted(binaries.iterdir()):
        if file.name in [
            'Organizer.Backend',
            'itop-legacy-import',
            'itop-key-export',
            'itop-team-crypto',
            'itop-session-watch',
            'itop-device-key',
            'itop-rdp',
        ]:
            subprocess.run(['codesign', '--force', '--sign', '-', str(file)], check=True)
    if args.macos_portable_rdp:
        # Record the signed worker's digest, which must match the executable inside the ZIP.
        audit_rdp('--macos-portable', platform)
    subprocess.run(['codesign', '--force', '--sign', '-', str(app)], check=True)
    subprocess.run(['codesign', '--verify', '--deep', '--strict', str(app)], check=True)
(out / 'build-status.json').write_text(
    json.dumps(
        dict(
            version=version,
            platform=platform,
            manualPlatformTest=False,
            publisherSignature='ad-hoc; not notarized' if mac else 'unsigned',
            architecture='C#/.NET 10 backend; Rust/egui frontend',
        ),
        indent=2,
    )
)
commit = args.code_commit or subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip()
mac_details = {}
if mac:
    mac_details['portableRdp'] = args.macos_portable_rdp
    if not args.code_commit:
        mac_details['localChanges'] = bool(
            subprocess.check_output(['git', 'status', '--porcelain', '--', 'native', 'assets', 'scripts'], cwd=root)
        )
scope = 'stable-release-candidate' if args.stable_candidate else 'development-preview'
(out / 'BUILD-INFO.json').write_text(
    json.dumps(
        dict(
            codeCommit=commit,
            platform=platform,
            completionScope=scope,
            embeddedRdp=embedded_rdp,
            **mac_details,
            **(
                {'runtime': 'Microsoft.NETCore.App 10.0.16+ (external, x64)', 'rustTarget': windows_target}
                if windows
                else {}
            ),
            completePlatformAcceptance=False,
        ),
        indent=2,
    )
    + '\n'
)
with zipfile.ZipFile(out.with_suffix('.zip'), 'w', zipfile.ZIP_DEFLATED) as archive:
    for path in out.rglob('*'):
        if path.is_file():
            archive.write(path, path.relative_to(out.parent))
