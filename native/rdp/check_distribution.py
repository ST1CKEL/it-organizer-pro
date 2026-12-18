"""Audit the staged RDP helper with GNU objdump, without executing any package file."""

import argparse
import datetime
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

# Keep these lists deliberately narrow. Review new dependencies before adding them.
WINDOWS_SYSTEM = set(
    """
advapi32.dll api-ms-win-core-path-l1-1-0.dll credui.dll crypt32.dll dbghelp.dll
kernel32.dll msvcrt.dll ncrypt.dll ntdll.dll ole32.dll rpcrt4.dll shell32.dll
shlwapi.dll user32.dll ws2_32.dll
""".split()
)
WINDOWS_RUNTIME = set(
    """
libfreerdp-client3.dll libfreerdp3.dll libwinpr3.dll libcrypto-3-x64.dll
libssl-3-x64.dll libgcc_s_seh-1.dll libwinpthread-1.dll
""".split()
)
LINUX_SYSTEM = {'libc.so.6', 'libfreerdp-client3.so.3', 'libfreerdp3.so.3', 'libwinpr3.so.3'}


# Source review in PROVENANCE.md. Names and embedded version strings alone are insufficient.
# A matching hash does not waive the additional lifecycle, dependency or notices checks.
OPENSSL_VERSION = '3.5.10'
OPENSSL_SUPPORT_END = datetime.date(2030, 4, 8)
WINDOWS_WORKER_HASH = '4b7cc0bc71d74720dc10e4154051940525002a720538c9b2cbb7f93ad61aa762'
WINDOWS_NOTICES_HASH = '86bca493b5e33844e104f0a7f2030b87b51c03c17c498e3948d434a27461e327'
WINDOWS_DLL_HASHES = {
    'libcrypto-3-x64.dll': '22875fd51c4ad97c7f17c3325095d93e67fcb4688ccc58c9f84ad3a1be2d9092',
    'libfreerdp-client3.dll': 'aa2f85884041f4d270be182e46b30ed9903c207a9f947971e1d7a543d5b28194',
    'libfreerdp3.dll': '0073c6ae33e4f6886dc4badb03451cd9e308c040ae76af5468638208fcbafbbd',
    'libgcc_s_seh-1.dll': '45e7411dedbdc7237383e3fcb87a7361e487c8bd69608caeed2a22864286a55d',
    'libssl-3-x64.dll': '0b2c73807c89dda1cd681b5d87d592f17cb74345a159c829fc0fe6ecaeb54a17',
    'libwinpr3.dll': '526ac40f099571b99e9801303c85bbd13ecc0058ad921a2e3906c2734ecb5681',
    'libwinpthread-1.dll': '74ac604e630a01969e35385a7ee569e5a666551c6a3519f84bdbb2dbe41bf3be',
}

# Exact DLL and corresponding signed source RPM compared for the Fedora 45 preview.
LIBGCC_SOURCE = {
    '45e7411dedbdc7237383e3fcb87a7361e487c8bd69608caeed2a22864286a55d': '5fad5e76958d738ebcf1d8e2f0bffbf2236b67227a0a29324c758723b633be4d',
}


def digest(path):
    with path.open('rb') as binary:
        return hashlib.file_digest(binary, 'sha256').hexdigest()


def dependencies(path, windows):
    output = subprocess.check_output(
        ['objdump', '-p', str(path.resolve())], env={**os.environ, 'LC_ALL': 'C'}, text=True
    )
    if windows:
        if 'file format pei-x86-64' not in output:
            raise ValueError(f'Expected x64 PE file: {path.name}')
        return sorted(set(re.findall(r'dll name:\s*(\S+)', output.lower())))
    if 'file format elf64-x86-64' not in output or re.search(r'(?m)^\s*(RUNPATH|RPATH)\s', output):
        raise ValueError('Expected Linux x64 worker without embedded library paths')
    return sorted(set(re.findall(r'(?m)^\s*NEEDED\s+(\S+)', output)))


def audit(worker, libgcc_source=None):
    windows = worker.name == 'itop-rdp.exe'
    root = worker.parent
    files, problems = {}, []
    report = {'platform': 'windows-x64' if windows else 'linux-x64', 'files': files, 'problems': problems}
    binaries = {worker.name: worker}
    for path in root.iterdir():
        name = path.name.lower()
        if name.endswith('.dll') or re.search(r'\.so(\.|$)', name):
            if windows and name in WINDOWS_RUNTIME and name not in binaries:
                binaries[name] = path
            else:
                problems.append(f'Unexpected library: {path.name}')
    for name, path in sorted(binaries.items()):
        if path.is_symlink() or not path.is_file():
            raise ValueError(f'Expected regular file: {name}')
        files[name] = {'sha256': digest(path), 'imports': dependencies(path, windows)}
    required = {'libfreerdp3.dll', 'libwinpr3.dll'} if windows else {'libfreerdp3.so.3', 'libwinpr3.so.3'}
    if not required.issubset(files[worker.name]['imports']):
        problems.append('Missing dynamic FreeRDP or WinPR dependency')
    todo = [worker.name]
    seen = set()
    while todo:
        name = todo.pop()
        if name in seen:
            continue
        seen.add(name)
        for dependency in files[name]['imports']:
            if dependency in (WINDOWS_SYSTEM if windows else LINUX_SYSTEM):
                continue
            if dependency not in binaries:
                problems.append(f'Unresolved import: {name} -> {dependency}')
            else:
                todo.append(dependency)
    for name in sorted(set(binaries) - seen):
        problems.append(f'No import from the RDP worker or its dependencies: {name}')
    if not windows:
        return report

    notices = root / 'RDP-NOTICES.txt'
    text = ''
    if notices.is_file() and not notices.is_symlink():
        text = notices.read_text(encoding='utf-8')
        report['noticesSha256'] = digest(notices)
    apache_markers = (
        'Apache License',
        '2. Grant of Copyright License.',
        '3. Grant of Patent License.',
        '4. Redistribution.',
        '9. Accepting Warranty or Additional Liability.',
        'END OF TERMS AND CONDITIONS',
    )
    if not all(marker in text for marker in apache_markers):
        problems.append('Missing or incomplete Apache license in RDP-NOTICES.txt')
    version_match = re.search(r'FreeRDP[^\n]*?\b(3\.\d+\.\d+)\b', text)
    if not version_match:
        problems.append('Missing FreeRDP version in RDP-NOTICES.txt')
    else:
        report['freerdp'] = version_match[1]
        version_bytes = b'\0' + version_match[1].encode('ascii') + b'\0'
        for name in ('libfreerdp3.dll', 'libfreerdp-client3.dll', 'libwinpr3.dll'):
            if name in binaries and version_bytes not in binaries[name].read_bytes():
                problems.append(f'FreeRDP version from RDP-NOTICES.txt not found in {name}')
    if 'libwinpthread-1.dll' in files:
        upstream = Path(__file__).with_name('winpthreads-14.0.0-COPYING.txt').read_text(encoding='utf-8')
        if upstream.strip() not in text:
            problems.append('Missing Winpthreads MIT and Lockless BSD notices')
    if 'libgcc_s_seh-1.dll' in files:
        if 'GCC RUNTIME LIBRARY EXCEPTION' not in text or 'GNU GENERAL PUBLIC LICENSE' not in text:
            problems.append('Missing GCC licenses')
        if libgcc_source is None or not libgcc_source.is_file() or libgcc_source.stat().st_size == 0:
            problems.append('Provide the corresponding libgcc sources as a companion download')
        else:
            report['libgccSource'] = {'file': libgcc_source.name, 'sha256': digest(libgcc_source)}
            expected = LIBGCC_SOURCE.get(files['libgcc_s_seh-1.dll']['sha256'])
            if expected != report['libgccSource']['sha256']:
                problems.append('Unverified libgcc DLL/source hash pair')
    if files[worker.name]['sha256'] != WINDOWS_WORKER_HASH:
        problems.append('Unreviewed Windows RDP worker checksum')
    if report.get('noticesSha256') != WINDOWS_NOTICES_HASH:
        problems.append('Unreviewed RDP-NOTICES.txt checksum')
    if 'libssl-3-x64.dll' not in files or 'libcrypto-3-x64.dll' not in files['libssl-3-x64.dll']['imports']:
        problems.append('Expected libssl-3-x64.dll linked to libcrypto-3-x64.dll')
    if 'libcrypto-3-x64.dll' in files:
        data = binaries['libcrypto-3-x64.dll'].read_bytes()
        match = re.search(rb'OpenSSL (\d+\.\d+\.\d+) ', data)
        version = match[1].decode('ascii') if match else None
        report['openssl'] = version
        if not version or not re.search(rf'OpenSSL {re.escape(version)}\b', text):
            problems.append('OpenSSL version absent or different in RDP-NOTICES.txt')
        if version != OPENSSL_VERSION:
            problems.append(f'OpenSSL {version} is outside upstream support or unreviewed, expected {OPENSSL_VERSION}')
        if datetime.datetime.now(datetime.UTC).date() >= OPENSSL_SUPPORT_END:
            problems.append(f'OpenSSL 3.5 support deadline reached on {OPENSSL_SUPPORT_END}')
    else:
        problems.append('Missing libcrypto-3-x64.dll')
    for name in sorted(files.keys() & WINDOWS_RUNTIME):
        if WINDOWS_DLL_HASHES.get(name) != files[name]['sha256']:
            problems.append(f'Unreviewed Windows DLL checksum: {name}')
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('worker', type=Path)
    parser.add_argument('--libgcc-source', type=Path, help='Exact source archive for separate distribution')
    args = parser.parse_args()
    if args.worker.name not in {'itop-rdp', 'itop-rdp.exe'}:
        parser.error('Pass the staged itop-rdp or itop-rdp.exe')
    try:
        result = audit(args.worker, args.libgcc_source)
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        parser.error(str(error))
    print(json.dumps(result, indent=2))
    return int(bool(result['problems']))


if __name__ == '__main__':
    sys.exit(main())
