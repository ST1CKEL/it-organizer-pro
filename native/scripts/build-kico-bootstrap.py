"""Build the signed-input Windows 1.1.2 → 1.1.3 KICO bootstrap in three stages.

Sign the outputs of guard and build separately before the next stage.
PAYLOAD requires the original adjacent .zip.minisig. No private key is used.
"""

import argparse
import hashlib
import io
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
BOOT = ROOT / 'native/bootstrap'
COMMIT = 'f8ae4e8cf0f6e5fa68d6b1a2926a14c38112cf55'
PAYLOAD = '4c946513ae93f1e4bbdcb3af095a6906cff2b8aba20ceaa7968b9f538808f602'
SIGNATURE = 'c64e8bc83210fea34e84262fc52f6608d021a5f634ff01f62e716702cf4c153b'
PUBLIC_KEY = 'RWSbjDZ6jskBvBmclv/BfBliaeYlXm2ViIplpmVO3lNQVMfSMEs7gZSg'
CERTIFICATE = '9975d603f4b1dd1acea832c643bbf4b5f5dc9e8db695f10cdc49bd181b6cc611'
SIGNER = runpy.run_path(str(ROOT / 'native/scripts/sign-windows-release.py'))
CHECK = SIGNER['checks']
FRONTEND = 'windows-x64/IT-Organizer-Pro/IT-Organizer-Pro.exe'
README = 'windows-x64/LIESMICH.md'
TEXT = (
    '# IT-Organizer Pro 1.1.3\n\nAutomatisches Startpaket für Windows 1.1.2. '
    'Die App lädt das geprüfte Hauptpaket von KICO. Bitte die App bei Abbruch am bisherigen Ort erneut öffnen.\n'
).encode()
LIMIT = 1024 * 1024
GCC = 'x86_64-w64-mingw32-gcc'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read_payload(path):
    if path.stat().st_size != 27_949_488:
        raise ValueError('Unexpected KICO payload size')
    data = path.read_bytes()
    if sha(data) != PAYLOAD:
        raise ValueError('Unexpected KICO payload hash')
    signature = path.with_suffix('.zip.minisig')
    if signature.stat().st_size > 16000 or sha(signature.read_bytes()) != SIGNATURE:
        raise ValueError('Unexpected KICO payload signature')
    kico = runpy.run_path(str(ROOT / 'native/distribution/prepare-kico-release.py'))
    try:
        kico['verify_signature'](
            signature,
            hashlib.blake2b(data).digest(),
            b'it-organizer-pro 1.1.3 windows x86_64',
            kico['decode'](PUBLIC_KEY),
        )
    except kico['InvalidSignature'] as error:
        raise ValueError('Invalid KICO payload signature') from error
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        if CHECK['inventory'](archive) != CHECK['BASE_FILES']:
            raise ValueError('Expected the 14-file KICO payload')
        return {name: archive.read(name) for name in archive.namelist()}


def checked_program(unsigned, signed, certificate):
    SIGNER['certificate_pin'](certificate, CERTIFICATE)
    data = signed.read_bytes()
    CHECK['verify_same_program'](signed.name, unsigned.read_bytes(), data)
    with tempfile.TemporaryDirectory() as work:
        stage = Path(work)
        # Verify the exact bytes that will be packaged.
        copy = stage / 'signed.exe'
        copy.write_bytes(data)
        SIGNER['verify_signature'](
            'osslsigncode', copy, certificate, CERTIFICATE, SIGNER['timestamp_roots'](None, stage)
        )
    if not all(s.encode('utf-16le') in data for s in ('1.1.3', 'IT-Organizer Pro')):
        raise ValueError(f'Unexpected Windows product version in {signed.name}')
    return data


def prepare(files, guard):
    starter = dict(files)
    starter.pop(FRONTEND)
    starter[README] = TEXT
    for name in CHECK['EXECUTABLES'] - {FRONTEND}:
        starter[name] = guard
    # The starter compares its own running image separately. Replace it last.
    manifest = [
        [
            name.removeprefix('windows-x64/'),
            len(files[name]),
            sha(files[name]),
            '' if name == FRONTEND else sha(starter[name]),
        ]
        for name in sorted(files, key=lambda n: (n == FRONTEND, n))
    ]
    return starter, json.dumps(manifest, separators=(',', ':')).encode()


def check_locks(root):
    subprocess.run([sys.executable, 'native/scripts/collect-licenses.py', '--check-locks'], cwd=root, check=True)


def guard():
    check_locks(ROOT)
    with tempfile.TemporaryDirectory() as work:
        obj = Path(work) / 'guard.o'
        output = Path(work) / 'guard-unsigned.exe'
        subprocess.run(['x86_64-w64-mingw32-windres', 'guard.rc', '-O', 'coff', '-o', obj], cwd=BOOT, check=True)
        subprocess.run(
            [
                GCC,
                '-Os',
                '-nostdlib',
                '-s',
                '-mwindows',
                '-Wl,--no-insert-timestamp,-e,pending',
                'guard.c',
                obj,
                '-lkernel32',
                '-o',
                output,
            ],
            cwd=BOOT,
            check=True,
        )
        return output.read_bytes()


def build(manifest):
    # GNU ld sorts import libraries by path. Keep the Cargo build tree
    # lexically before the MinGW toolchain, as in the original release.
    with tempfile.TemporaryDirectory(prefix='itop-113-bootstrap-') as work:
        tmp = Path(work)
        src = tmp / 'src'
        src.mkdir()
        subprocess.run(['git', 'archive', '--output', tmp / 'source.tar', COMMIT], cwd=ROOT, check=True)
        with tarfile.open(tmp / 'source.tar') as tree:
            tree.extractall(src, filter='data')
        frontend = src / 'native/frontend'
        cargo = frontend / 'Cargo.toml'
        text = cargo.read_text(encoding='utf-8')
        original = '"Win32_System_WinRT"'
        if text.count(original) != 1:
            raise ValueError('Unexpected frontend Cargo.toml')
        features = original + ', "Win32_System_Com", "Win32_UI_Shell", "Win32_Networking_WinHttp"'
        cargo.write_text(text.replace(original, features), encoding='utf-8')
        for name in ('main.rs', 'transfer.rs'):
            shutil.copyfile(BOOT / name, frontend / 'src' / name)
        (frontend / 'src/bootstrap.json').write_bytes(manifest)
        check_locks(src)
        env = os.environ.copy()
        env.update(
            CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=GCC,
            CARGO_TARGET_DIR=str(frontend / 'target'),
            CARGO_PROFILE_RELEASE_LTO='fat',
            CARGO_PROFILE_RELEASE_PANIC='abort',
            CARGO_PROFILE_RELEASE_OPT_LEVEL='s',
            CARGO_PROFILE_RELEASE_CODEGEN_UNITS='1',
            RUSTFLAGS=' '.join(
                [
                    '-C link-arg=-Wl,--no-insert-timestamp -C link-arg=-static-libgcc',
                    f'--remap-path-prefix={src}=/src',
                    f'--remap-path-prefix={Path.home() / ".cargo"}=/cargo',
                    f'--remap-path-prefix={env.get("RUSTUP_HOME", Path.home() / ".rustup")}=/rustup',
                ]
            ),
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
                '--bin',
                'it-organizer-native',
            ],
            cwd=src,
            env=env,
            check=True,
        )
        return (frontend / 'target' / target / 'release/it-organizer-native.exe').read_bytes()


def package(starter, manifest, frontend):
    if manifest not in frontend or PAYLOAD.encode() not in frontend:
        raise ValueError('Missing or inconsistent embedded KICO manifest or payload hash')
    data = io.BytesIO()
    with zipfile.ZipFile(data, 'w') as archive:
        for name, blob in sorted({**starter, FRONTEND: frontend}.items()):
            # Fixed entry dates make repeated packaging byte-for-byte identical.
            entry = zipfile.ZipInfo(name)
            entry.create_system = 3
            archive.writestr(entry, blob, compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
    if data.tell() > LIMIT:
        raise ValueError('Bootstrap exceeds the 1 MiB download budget')
    with zipfile.ZipFile(data) as archive:
        if CHECK['inventory'](archive) != CHECK['BASE_FILES'] or archive.testzip() is not None:
            raise ValueError('Invalid bootstrap ZIP')
    return data.getvalue()


def run(args):
    if args.output.exists():
        raise FileExistsError(args.output)
    if args.command == 'guard':
        result = guard()
    else:
        files = read_payload(args.payload)
        verified = checked_program(args.guard_unsigned, args.guard_signed, args.certificate)
        starter, manifest = prepare(files, verified)
        if args.command == 'build':
            result = build(manifest)
        else:
            check_locks(ROOT)
            frontend = checked_program(args.frontend_unsigned, args.frontend_signed, args.certificate)
            result = package(starter, manifest, frontend)
    with args.output.open('xb') as output:
        output.write(result)
    print(sha(result), args.output)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    actions = parser.add_subparsers(dest='command', required=True)
    for name, help_text in (
        ('guard', 'Build the unsigned placeholder PE using MinGW-w64'),
        ('build', 'Build the unsigned Rust frontend from the pinned source commit'),
        ('package', 'Verify both signatures and assemble the 14-file bootstrap ZIP'),
    ):
        action = actions.add_parser(name, help=help_text)
        if name != 'guard':
            action.add_argument('payload', type=Path, help='Pinned Windows ZIP with adjacent .zip.minisig')
            action.add_argument('guard_unsigned', type=Path)
            action.add_argument('guard_signed', type=Path)
            action.add_argument('certificate', type=Path, help='Public publisher certificate in PEM format')
        if name == 'package':
            action.add_argument('frontend_unsigned', type=Path)
            action.add_argument('frontend_signed', type=Path)
        action.add_argument('output', type=Path, help='New output file, must not already exist')
    try:
        run(parser.parse_args())
    except (OSError, ValueError, zipfile.BadZipFile, subprocess.CalledProcessError) as error:
        parser.exit(1, f'{error}\n')


if __name__ == '__main__':
    main()
