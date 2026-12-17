"""Build the 14-file Windows update for the original 1.1.2 installer.

Use the signed 1.1.3 ZIP as the only source of existing binaries. Build the
frontend against the tagged tree plus the explicitly listed source files.
The Microsoft archive is used for hashes only, never redistributed.
"""

import argparse
import hashlib
import json
import os
import runpy
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TAG_COMMIT = '7d5f2edad5d11722c688e5ec21bfce33b3969f38'
ORIGINAL = 'b188fdbe899f673c0be3da058f61bea7932fe6a5adc861e878ec8a7ecfa1785a'
CERTIFICATE = '9975d603f4b1dd1acea832c643bbf4b5f5dc9e8db695f10cdc49bd181b6cc611'
FRONTEND = 'windows-x64/IT-Organizer-Pro/IT-Organizer-Pro.exe'
CHANGES = [
    'Cargo.toml',
    'src/bridge.rs',
    'src/main.rs',
    'src/kico_upgrade.rs',
    'src/kico_runtime.rs',
    'src/kico_start.rs',
    'src/kico_recovery.rs',
]
SIGNER = runpy.run_path(str(ROOT / 'native/scripts/sign-windows-release.py'))
CHECK = SIGNER['checks']
RUNTIME = 'dotnet-runtime-10.0.16-win-x64.zip'
HEADER = """# Automatisches Windows-Update von 1.1.2 auf 1.1.3

Diese Ausgabe ist für „Update installieren und neu starten“ in 1.1.2 bestimmt.
Die Oberfläche richtet beim Start die signierten RDP-Dateien ein. Ist keine
.NET 10 Runtime x64 ab 10.0.16 installiert, lädt die Anwendung die geprüfte
Version 10.0.16 von Microsoft in das lokale Benutzerprofil. Dafür ist einmalig
Zugriff auf builds.dotnet.microsoft.com erforderlich. Das Originalarchiv und
die einzelnen Dateien werden auf Übereinstimmung mit den hinterlegten
Prüfsummen kontrolliert. Eine installierte passende Systemversion hat Vorrang.

Bei langsamen Verbindungen zeigt die App den Downloadfortschritt an. Solange
Daten ankommen, läuft der Download der Laufzeit ohne feste Gesamtdauer.
Bei Abbruch nach der Sicherung startet die geprüfte Vorversion. Zum erneuten
Versuch die App wieder aus dem ursprünglichen Installationsordner öffnen.
Für das erste Update-ZIP gilt weiterhin das Zeitlimit der alten App von fünf
Minuten. Bei sehr langsamen Verbindungen ist das manuelle Paket verfügbar.

Das separate Paket mit 23 Dateien und der Update-Assistent auf GitHub sind
für den manuellen Wechsel gedacht. Dieses 14-Dateien-Archiv lässt sich mit
dem Assistenten nicht installieren. Die beiden Pakete haben eigene Signaturen.

"""


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read_original(source):
    if sha(source.read_bytes()) != ORIGINAL:
        raise ValueError('Expected the verified GitHub release v1.1.3')
    with zipfile.ZipFile(source) as original:
        if CHECK['inventory'](original) != CHECK['RDP_FILES']:
            raise ValueError('Expected the full RDP release')
        files = {path: original.read(path) for path in original.namelist()}
    runpy.run_path(str(ROOT / 'native/scripts/check-windows-bundle.py'))['verify'](
        files[CHECK['PROGRAMS'] + 'Organizer.Backend.exe'], '1.1.3'
    )
    return files


def runtime_manifest(path):
    evidence = json.loads((ROOT / 'native/scripts/license-evidence.json').read_text(encoding='utf-8'))
    if hashlib.sha512(path.read_bytes()).hexdigest() != evidence['windows_test_runtime'][RUNTIME]:
        raise ValueError('Unexpected Microsoft runtime archive')
    with zipfile.ZipFile(path) as archive:
        manifest = {n: sha(archive.read(n)) for n in archive.namelist() if not n.endswith('/')}
    return json.dumps(manifest, sort_keys=True).encode()


def build(files, runtime, output):
    if output.exists():
        raise FileExistsError(output)
    with tempfile.TemporaryDirectory(prefix='itop-113-') as work:
        tmp = Path(work)
        resources = tmp / 'resources'
        resources.mkdir()
        (resources / 'runtime.json').write_bytes(runtime_manifest(runtime))
        for name in (CHECK['RDP_FILES'] - CHECK['BASE_FILES']) | {CHECK['STATUS']}:
            (resources / Path(name).name).write_bytes(files[name])
        src = tmp / 'src'
        src.mkdir()
        subprocess.run(['git', 'archive', '--output', tmp / 'source.tar', TAG_COMMIT], cwd=ROOT, check=True)
        with tarfile.open(tmp / 'source.tar') as tree:
            tree.extractall(src, filter='data')
        for change in CHANGES:
            relative = Path('native/frontend') / change
            shutil.copyfile(ROOT / relative, src / relative)
        subprocess.run([sys.executable, 'native/scripts/collect-licenses.py', '--check-locks'], cwd=src, check=True)
        env = os.environ.copy()
        env['ITOP_COMPAT_RESOURCES'] = str(resources)
        env['CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER'] = 'x86_64-w64-mingw32-gcc'
        env['CARGO_TARGET_DIR'] = str(src / 'native/frontend/target')
        env['RUSTFLAGS'] = ' '.join(
            [
                '-C link-arg=-Wl,--no-insert-timestamp -C link-arg=-static-libgcc',
                f'--remap-path-prefix={src}=/src',
                f'--remap-path-prefix={env.get("CARGO_HOME", Path.home() / ".cargo")}=/cargo',
                f'--remap-path-prefix={env.get("RUSTUP_HOME", Path.home() / ".rustup")}=/rustup',
                f'--remap-path-prefix={tmp}=/build',
            ]
        )
        target = 'x86_64-pc-windows-gnu'
        subprocess.run(
            [
                'cargo',
                'build',
                '--manifest-path',
                'native/frontend/Cargo.toml',
                '--release',
                '--locked',
                '--target',
                target,
                '--features',
                'kico-112',
            ],
            check=True,
            cwd=src,
            env=env,
        )
        with output.open('xb') as dest:
            dest.write((src / 'native/frontend/target' / target / 'release/it-organizer-native.exe').read_bytes())


def package(files, runtime, unsigned, signed, certificate, output):
    SIGNER['certificate_pin'](certificate, CERTIFICATE)
    data = signed.read_bytes()
    CHECK['verify_same_program'](FRONTEND, unsigned.read_bytes(), data)
    with tempfile.TemporaryDirectory(prefix='itop-113-') as work:
        SIGNER['verify_signature'](
            'osslsigncode', signed, certificate, CERTIFICATE, SIGNER['timestamp_roots'](None, Path(work))
        )
    extra = CHECK['RDP_FILES'] - CHECK['BASE_FILES']
    for name in extra | {CHECK['STATUS']}:
        if files[name] not in data:
            raise ValueError(f'Original payload missing: {name}')
    if runtime_manifest(runtime) not in data:
        raise ValueError('Missing runtime manifest')
    if not all(s.encode('utf-16le') in data for s in ('1.1.3', 'IT-Organizer Pro')):
        raise ValueError('Unexpected frontend version')
    build = json.loads(files[CHECK['BUILD']])
    build.update(
        kicoTransitionFrom='1.1.2',
        rdpStorage='frontend-resources',
        originalZipSha256=ORIGINAL,
        frontendSourceSha256={n: sha((ROOT / 'native/frontend' / n).read_bytes()) for n in CHANGES},
        installedRdp={p: sha(files[p]) for p in sorted(extra)},
    )
    result = {name: files[name] for name in CHECK['BASE_FILES']}
    result[FRONTEND] = data
    result[CHECK['BUILD']] = (json.dumps(build, indent=2) + '\n').encode()
    result['windows-x64/LIESMICH.md'] = HEADER.encode() + files['windows-x64/LIESMICH.md']
    result['windows-x64/licenses/THIRD-PARTY-NOTICES.txt'] += b'\n\n' + files[CHECK['RDP_NOTICES']]
    with zipfile.ZipFile(output, 'x', zipfile.ZIP_DEFLATED) as archive:
        for path in sorted(result):
            archive.writestr(path, result[path])
    with zipfile.ZipFile(output) as archive:
        if CHECK['inventory'](archive) != CHECK['BASE_FILES'] or archive.testzip() is not None:
            raise ValueError('Unexpected compatibility ZIP')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('original', type=Path)
    parser.add_argument('runtime', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--package', nargs=3, type=Path, metavar=('UNSIGNED', 'SIGNED', 'CERTIFICATE'))
    args = parser.parse_args()
    if (ROOT / 'native/version.txt').read_text().strip() != '1.1.3':
        parser.error('Use commit a6bbaa0cff9e320b1382837246a6ce3764db14db for this historical build.')
    files = read_original(args.original)
    if args.package:
        package(files, args.runtime, *args.package, args.output)
    else:
        build(files, args.runtime, args.output)
    print(sha(args.output.read_bytes()), args.output)


if __name__ == '__main__':
    main()
