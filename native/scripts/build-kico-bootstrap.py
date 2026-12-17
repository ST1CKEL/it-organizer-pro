"""Build the signed-input Windows 1.1.3 → 1.1.4 KICO bootstrap in three stages.

Sign the outputs of guard, guard-dll and build separately before the next stage.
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
COMMIT = '2ccb12d79bb8378bff707706aae9a70339d341ff'
PAYLOAD = '4533939186ef1ff29840c3bc7ad53832274c325a14d89514a4a890f105c1d3ae'
SIGNATURE = 'b9c0b35d34091e9f631626dd6a42aaa3540c37ad58387163ebb8d56cf6961e95'
PUBLIC_KEY = 'RWSbjDZ6jskBvBmclv/BfBliaeYlXm2ViIplpmVO3lNQVMfSMEs7gZSg'
CERTIFICATE = '9975d603f4b1dd1acea832c643bbf4b5f5dc9e8db695f10cdc49bd181b6cc611'
SIGNER = runpy.run_path(str(ROOT / 'native/scripts/sign-windows-release.py'))
CHECK = SIGNER['checks']
FRONTEND = 'windows-x64/IT-Organizer-Pro/IT-Organizer-Pro.exe'
README = 'windows-x64/LIESMICH.md'
TEXT = (
    '# IT-Organizer Pro 1.1.4\n\nAutomatisches Startpaket für Windows 1.1.3. '
    'Die App lädt das geprüfte Hauptpaket von KICO. Bitte die App bei Abbruch am bisherigen Ort erneut öffnen.\n'
).encode()
PAYLOAD_SIZE = 27_925_516
LIMIT = 1024 * 1024
GCC = 'x86_64-w64-mingw32-gcc'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read_payload(path):
    if path.stat().st_size != PAYLOAD_SIZE:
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
            b'it-organizer-pro 1.1.4 windows x86_64',
            kico['decode'](PUBLIC_KEY),
        )
    except kico['InvalidSignature'] as error:
        raise ValueError('Invalid KICO payload signature') from error
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        if CHECK['inventory'](archive) != CHECK['RDP_FILES']:
            raise ValueError('Expected the 23-file KICO payload')
        status = CHECK['read_metadata'](archive, CHECK['STATUS'])
        build = CHECK['read_metadata'](archive, CHECK['BUILD'])
        if (status['version'], status['platform'], build['embeddedRdp']) != ('1.1.4', 'windows-x64', True):
            raise ValueError('Unexpected KICO payload version, platform or RDP support')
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
    if not all(s.encode('utf-16le') in data for s in ('1.1.4', 'IT-Organizer Pro')):
        raise ValueError(f'Unexpected Windows product version in {signed.name}')
    return data


def prepare(files, guard, dll):
    starter = dict(files)
    starter.pop(FRONTEND)
    starter[README] = TEXT
    for name in CHECK['ALL_BINARIES'] - {FRONTEND}:
        starter[name] = dll if name.endswith('.dll') else guard
    # Keep the 1.1.3 worker's inventory and bind every temporary binary to
    # its actual bytes. Only the complete payload contains the real module.
    build = json.loads(files[CHECK['BUILD']])
    build.update(kicoTransitionFrom='1.1.3', rdpStorage='pending-update', payloadSha256=PAYLOAD)
    starter[CHECK['BUILD']] = json.dumps(build, sort_keys=True).encode()
    report = {
        'platform': 'windows-x64',
        'kind': 'pending-update',
        'problems': [],
        'noticesSha256': sha(starter[CHECK['RDP_NOTICES']]),
        'files': {Path(n).name: {'sha256': sha(starter[n])} for n in CHECK['RDP_BINARIES']},
    }
    starter[CHECK['RDP_REPORT']] = json.dumps(report, sort_keys=True).encode()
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


def guard(dll=False):
    check_locks(ROOT)
    with tempfile.TemporaryDirectory() as work:
        obj = Path(work) / 'guard.o'
        output = Path(work) / ('guard-unsigned.dll' if dll else 'guard-unsigned.exe')
        define = ['-DBUILD_DLL'] if dll else []
        entry = 'DllMain' if dll else 'pending'
        subprocess.run(
            ['x86_64-w64-mingw32-windres', *define, 'guard.rc', '-O', 'coff', '-o', obj], cwd=BOOT, check=True
        )
        subprocess.run(
            [
                GCC,
                '-Os',
                '-nostdlib',
                '-s',
                *define,
                # MinGW derives a DLL's default image base from its absolute
                # output path. Pin the released value across temporary trees.
                *(['-shared', '-Wl,--image-base,0x257ed0000'] if dll else ['-mwindows']),
                f'-Wl,--no-insert-timestamp,-e,{entry}',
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
    with tempfile.TemporaryDirectory(prefix='itop-114-bootstrap-') as work:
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
        shutil.copyfile(BOOT / 'recovery.rs', frontend / 'src/kico_recovery.rs')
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
        if CHECK['inventory'](archive) != CHECK['RDP_FILES'] or archive.testzip() is not None:
            raise ValueError('Invalid bootstrap ZIP')
    return data.getvalue()


def run(args):
    if args.output.exists():
        raise FileExistsError(args.output)
    if args.command in ('guard', 'guard-dll'):
        result = guard(args.command == 'guard-dll')
    else:
        files = read_payload(args.payload)
        verified = checked_program(args.guard_unsigned, args.guard_signed, args.certificate)
        dll = checked_program(args.dll_unsigned, args.dll_signed, args.certificate)
        starter, manifest = prepare(files, verified, dll)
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
        ('guard-dll', 'Build the temporary DLL which refuses to load'),
        ('build', 'Build the unsigned Rust frontend from the pinned source commit'),
        ('package', 'Verify signatures and assemble the 23-file bootstrap ZIP'),
    ):
        action = actions.add_parser(name, help=help_text)
        if name not in ('guard', 'guard-dll'):
            action.add_argument('payload', type=Path, help='Pinned Windows ZIP with adjacent .zip.minisig')
            action.add_argument('guard_unsigned', type=Path)
            action.add_argument('guard_signed', type=Path)
            action.add_argument('dll_unsigned', type=Path)
            action.add_argument('dll_signed', type=Path)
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
