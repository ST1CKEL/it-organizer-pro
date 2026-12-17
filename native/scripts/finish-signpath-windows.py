"""Verify the returned Windows binaries and record Authenticode status in the final ZIP."""

import argparse
import datetime
import hashlib
import json
import os
import re
import runpy
import struct
import subprocess
import tempfile
import zipfile
from pathlib import Path

STATUS = 'windows-x64/build-status.json'
BUILD = 'windows-x64/BUILD-INFO.json'
PROGRAMS = 'windows-x64/IT-Organizer-Pro/'
EXECUTABLES = {
    PROGRAMS + name + '.exe'
    for name in ('IT-Organizer-Pro', 'Organizer.Backend', 'itop-legacy-import', 'itop-key-export', 'itop-team-crypto')
}
BASE_FILES = EXECUTABLES | {
    STATUS,
    BUILD,
    'windows-x64/LICENSE',
    'windows-x64/LIESMICH.md',
    'windows-x64/licenses/LICENSE',
    'windows-x64/licenses/NotoEmoji-OFL.txt',
    'windows-x64/licenses/SourceCodePro-LICENSE.md',
    'windows-x64/licenses/THIRD-PARTY-NOTICES.txt',
    'windows-x64/licenses/UnicodeFallback-OFL.txt',
}
RDP_REPORT = 'windows-x64/RDP-BUILD.json'
RDP_NOTICES = PROGRAMS + 'RDP-NOTICES.txt'
RDP_BINARIES = {
    PROGRAMS + name
    for name in (
        'itop-rdp.exe',
        'libcrypto-3-x64.dll',
        'libssl-3-x64.dll',
        'libfreerdp3.dll',
        'libfreerdp-client3.dll',
        'libwinpr3.dll',
        'libwinpthread-1.dll',
    )
}
RDP_FILES = BASE_FILES | RDP_BINARIES | {RDP_REPORT, RDP_NOTICES}
ALL_BINARIES = EXECUTABLES | RDP_BINARIES


def read_metadata(archive, name):
    def unique_keys(pairs):
        result = dict(pairs)
        if len(result) != len(pairs):
            raise ValueError(f'Duplicate JSON key in {name}')
        return result

    if archive.getinfo(name).file_size > 65536:
        raise ValueError(f'Oversized Windows metadata: {name}')
    data = json.loads(archive.read(name), object_pairs_hook=unique_keys)
    if not isinstance(data, dict):
        raise ValueError(f'Expected a JSON object in {name}')
    return data


def build_status(archive):
    status = read_metadata(archive, STATUS)
    build = read_metadata(archive, BUILD)
    if (
        status.get('platform') != 'windows-x64'
        or build.get('platform') != 'windows-x64'
        or build.get('completionScope') != 'stable-release-candidate'
        or build.get('embeddedRdp', False) is not (RDP_REPORT in archive.namelist())
        or status.get('publisherSignature') != 'unsigned'
        or not isinstance(status.get('version'), str)
        or not re.fullmatch(r'(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}', status.get('version', ''))
    ):
        raise ValueError('Expected an unsigned Windows release candidate matching its package contents')
    return status


def inventory(archive):
    entries = archive.infolist()
    names = {entry.filename for entry in entries}
    if len(names) != len(entries):
        raise ValueError('Duplicate ZIP entry')
    if names not in (BASE_FILES, RDP_FILES):
        raise ValueError('Unexpected Windows package inventory or incomplete RDP module')
    if sum(entry.file_size for entry in entries) > 1024**3:
        raise ValueError('Windows package is too large')
    for entry in entries:
        if (
            entry.orig_filename != entry.filename
            or entry.external_attr >> 16 & 0xF000 not in (0, 0x8000)
            or entry.external_attr & 0x410  # Windows directory or reparse point
            or not 0 < entry.file_size <= 512 * 1024**2
        ):
            raise ValueError(f'Invalid Windows package member: {entry.filename}')
    return names


def checked_rdp_report(archive, files):
    if RDP_REPORT not in files:
        return None
    # Bind the actual candidate to the source review independently of the ZIP's own manifest.
    policy = runpy.run_path(str(Path(__file__).resolve().parents[1] / 'rdp/check_distribution.py'))
    report = read_metadata(archive, RDP_REPORT)
    notices = archive.read(RDP_NOTICES)
    if (
        report.get('platform') != 'windows-x64'
        or report.get('problems') != []
        or report.get('openssl') != policy['OPENSSL_VERSION']
        or datetime.datetime.now(datetime.UTC).date() >= policy['OPENSSL_SUPPORT_END']
        or not isinstance(report.get('files'), dict)
        or set(report['files']) != {Path(name).name for name in RDP_BINARIES}
        or report.get('noticesSha256') != policy['WINDOWS_NOTICES_HASH']
        or hashlib.sha256(notices).hexdigest() != policy['WINDOWS_NOTICES_HASH']
        or f"FreeRDP and WinPR {report.get('freerdp')} ".encode() not in notices
    ):
        raise ValueError('Unreviewed RDP manifest, OpenSSL version or notices')
    pins = {**policy['WINDOWS_DLL_HASHES'], 'itop-rdp.exe': policy['WINDOWS_WORKER_HASH']}
    for path in RDP_BINARIES:
        name = Path(path).name
        item = report['files'][name]
        if (
            not isinstance(item, dict)
            or item.get('sha256') != pins[name]
            or hashlib.sha256(archive.read(path)).hexdigest() != pins[name]
        ):
            raise ValueError(f'Unreviewed unsigned RDP binary: {name}')
    return report


def write_release(original, stage, output, status, report):
    if report is not None:
        for name, item in report['files'].items():
            item['unsignedSha256'] = item['sha256']
            item['sha256'] = hashlib.sha256((stage / name).read_bytes()).hexdigest()
    result = stage / 'release.zip'
    with zipfile.ZipFile(result, 'x') as finished:
        for entry in original.infolist():
            if entry.filename == STATUS:
                data = (json.dumps(status, indent=2) + '\n').encode()
            elif entry.filename == RDP_REPORT:
                data = (json.dumps(report, indent=2) + '\n').encode()
            elif entry.filename in ALL_BINARIES:
                data = (stage / Path(entry.filename).name).read_bytes()
            else:
                data = original.read(entry)
            finished.writestr(entry, data)
        finished.comment = original.comment
    # Publish only the complete ZIP without replacing a previous result.
    os.link(result, output)


def verify_same_program(name, original, signed):
    """These unsigned PE32+ candidates may change only in the fields used for signing."""
    if len(original) < 64 or original[:2] != b'MZ':
        raise ValueError(f'Invalid Windows program: {name}')
    pe_header = struct.unpack_from('<I', original, 0x3C)[0]
    optional_header = pe_header + 24
    checksum = optional_header + 64
    # The fifth PE32+ data directory holds a file offset and size for WIN_CERTIFICATE.
    cert_entry = optional_header + 112 + 4 * 8
    header_end = cert_entry + 8
    if (
        header_end > len(original)
        or header_end > len(signed)
        or original[pe_header : pe_header + 4] != b'PE\0\0'
        or struct.unpack_from('<H', original, optional_header)[0] != 0x20B
        or struct.unpack_from('<H', original, pe_header + 20)[0] < header_end - optional_header
        or struct.unpack_from('<I', original, optional_header + 108)[0] < 5
        or original[cert_entry:header_end] != bytes(8)
    ):
        raise ValueError(f'Expected an unsigned PE32+ candidate: {name}')
    offset, size = struct.unpack_from('<II', signed, cert_entry)
    padding = -len(original) % 8
    if size == 0 or offset != len(original) + padding or offset + size != len(signed):
        raise ValueError(f'Missing or misplaced embedded certificate: {name}')
    before, after = memoryview(original), memoryview(signed)
    if (
        before[:checksum] != after[:checksum]
        or before[checksum + 4 : cert_entry] != after[checksum + 4 : cert_entry]
        or before[header_end:] != after[header_end : len(original)]
        or after[len(original) : offset] != bytes(padding)
    ):
        raise ValueError(f'The signed program differs from the original build: {name}')


def finalize(unsigned, returned, output):
    output.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(unsigned) as original, zipfile.ZipFile(returned) as signed:
        files = inventory(original)
        if inventory(signed) != files:
            raise ValueError('The signing service returned a different package inventory')
        status = build_status(original)
        report = checked_rdp_report(original, files)
        with tempfile.TemporaryDirectory(dir=output.parent) as tmp:
            stage = Path(tmp)
            for name in sorted(files):
                if name in ALL_BINARIES:
                    binary = signed.read(name)
                    verify_same_program(name, original.read(name), binary)
                    (stage / Path(name).name).write_bytes(binary)
                elif original.read(name) != signed.read(name):
                    raise ValueError(f'The signing service changed {name}')
            verifier = Path(__file__).with_name('verify-signpath-windows.ps1')
            subprocess.run(['pwsh', '-NoProfile', '-NonInteractive', '-File', str(verifier), str(stage)], check=True)
            status['publisherSignature'] = 'Authenticode, SignPath Foundation, timestamped'
            write_release(original, stage, output, status, report)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--version', action='store_true', help='Print the package version as a GitHub Actions output')
    parser.add_argument('unsigned', type=Path)
    parser.add_argument('returned', type=Path, nargs='?')
    parser.add_argument('output', type=Path, nargs='?')
    args = parser.parse_args()
    if args.version:
        if args.returned or args.output:
            parser.error('--version takes only the unsigned package path')
        with zipfile.ZipFile(args.unsigned) as archive:
            checked_rdp_report(archive, inventory(archive))
            print('version=' + build_status(archive)['version'])
    else:
        if not (args.returned and args.output):
            parser.error('specify the unsigned, returned and final ZIP paths')
        finalize(args.unsigned, args.returned, args.output)
