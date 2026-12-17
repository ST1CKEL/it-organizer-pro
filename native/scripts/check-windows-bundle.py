"""Audit the .NET 10 Windows single-file bundle without launching it.

A framework-dependent apphost has no CoreCLR. Restore can still download runtime
packs, so check the published bundle itself before selecting distribution terms.
See dotnet/runtime HostModel/Bundle/{Manifest,FileEntry}.cs, bundle format v6.
"""

import argparse
import hashlib
import json
import struct
from pathlib import Path

MARKER = bytes.fromhex('8b1202b96a612038727b930214d7a03213f5b9e6efae3318ee3b2dce24b36aae')
# .text of the verified Microsoft.NETCore.App.Host.win-x64 10.0.16 apphost.exe.
HOST_CODE = '0268b1011057c783acb003a54d61af8f3db469a2d1b161a52c939ed4a38b3c37'
RUNTIME = {'name': 'Microsoft.NETCore.App', 'version': '10.0.16'}
CONFIG = 'Organizer.Backend.runtimeconfig.json'
DEPS = 'Organizer.Backend.deps.json'
FILES = {
    'Organizer.Backend.dll': 1,
    'Organizer.Team.Client.dll': 1,
    'Organizer.Team.Protocol.dll': 1,
    'BouncyCastle.Cryptography.dll': 1,
    'Microsoft.Extensions.DependencyInjection.Abstractions.dll': 1,
    'Microsoft.Extensions.Logging.Abstractions.dll': 1,
    'Renci.SshNet.dll': 1,
    DEPS: 3,
    CONFIG: 4,
}


def verify(data, version):
    marker = data.find(MARKER)
    if marker < 8 or data.count(MARKER) != 1 or data[:2] != b'MZ':
        raise ValueError('Missing unique .NET bundle marker')
    if hashlib.sha256(data[0x400:0x18800]).hexdigest() != HOST_CODE:
        raise ValueError('Expected the reviewed .NET 10.0.16 x64 apphost without an embedded runtime')
    header = struct.unpack_from('<Q', data, marker - 8)[0]
    if header > len(data) - 13 or struct.unpack_from('<III', data, header) != (6, 0, len(FILES)):
        raise ValueError('Unexpected .NET bundle format or file count')
    # Our bundle ID and file names are short ASCII strings with one-byte length prefixes.
    pos = header + 13 + data[header + 12]
    deps_offset, deps_size, config_offset, config_size, flags = struct.unpack_from('<5Q', data, pos)
    pos += 40
    entries = {}
    end = marker + len(MARKER)
    for _ in FILES:
        offset, size, compressed, kind, length = struct.unpack_from('<3QBB', data, pos)
        pos += 26
        name = data[pos : pos + length].decode('ascii')
        pos += length
        if name in entries or FILES.get(name) != kind:
            raise ValueError(f'Unreviewed or duplicate .NET file: {name}')
        if not size or compressed or offset < end or offset + size > header:
            raise ValueError(f'Invalid .NET file range: {name}')
        end = offset + size
        entries[name] = (offset, size)
    if flags or entries[DEPS] != (deps_offset, deps_size) or entries[CONFIG] != (config_offset, config_size):
        raise ValueError('Mismatched .NET configuration metadata')
    options = json.loads(data[config_offset : config_offset + config_size])['runtimeOptions']
    if options.get('framework') != RUNTIME or {'frameworks', 'includedFrameworks'} & options.keys():
        raise ValueError('The Windows package requires a separately installed .NET 10.0.16 runtime')
    dependencies = json.loads(data[deps_offset : deps_offset + deps_size])['libraries']
    if f'Organizer.Backend/{version}' not in dependencies or any(
        k.lower().startswith('runtimepack.') for k in dependencies
    ):
        raise ValueError('Unexpected backend version or bundled runtime')
    return sorted(entries)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('backend', type=Path)
    parser.add_argument('version')
    args = parser.parse_args()
    try:
        print(json.dumps(verify(args.backend.read_bytes(), args.version)))
    except (OSError, ValueError, KeyError, TypeError, struct.error) as error:
        parser.error(str(error))
