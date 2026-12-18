"""Preserve the lazy load of System.IO.Pipes by the running Linux 1.1.2 updater.

The old .NET single-file process reopens its original pathname *after* the
transaction has replaced it. It still uses the location in its old manifest.
Relocate the current SDK's assembly before signing, without copying old code.
Only the reviewed Linux x64 compressed .NET bundle v6 layout is supported.
"""

import argparse
import struct
import zlib
from pathlib import Path

# Microsoft.NET.HostModel.Bundle, single-file header pointer in the apphost.
MARKER = bytes.fromhex('8b1202b96a612038727b930214d7a03213f5b9e6efae3318ee3b2dce24b36aae')
ENTRY = struct.Struct('<QQQBB')
PIPES = 'System.IO.Pipes.dll'
# Published Linux 1.1.2, archive SHA-256 af39ffddca84bbfc21a00132a457bdd7cd28042e0d2eb66c279123cb421f92dc
OFFSET, RAW, LIMIT = 17449033, 127272, 64014


def require(condition):
    if not condition:
        raise ValueError('Unexpected Linux single-file layout. Review the 1.1.2 update path before signing.')


def manifest(data):
    marker = data.find(MARKER)
    require(data.startswith(b'\x7fELF') and marker >= 8 and data.count(MARKER) == 1)
    header = struct.unpack_from('<Q', data, marker - 8)[0]
    major, minor, count = struct.unpack_from('<III', data, header)
    require((major, minor) == (6, 0) and 0 < count < 1024 and data[header + 12] < 128)
    # The bundle ID and all relative names in this package use one-byte lengths.
    pos = header + 13 + data[header + 12] + 40
    entries = {}
    ranges = []
    for _ in range(count):
        start, size, packed, kind, length = ENTRY.unpack_from(data, pos)
        end = start + (packed or size)
        require(marker + len(MARKER) <= start < end <= header and 0 < length < 128)
        name = data[pos + ENTRY.size : pos + ENTRY.size + length].decode('ascii')
        require(name not in entries)
        ranges.append((start, end))
        entries[name] = (pos - header, start, end, size, packed, kind)
        pos += ENTRY.size + length
    require(pos == len(data) and PIPES in entries)
    ranges.sort()
    require(all(a[1] <= b[0] for a, b in zip(ranges, ranges[1:])))
    return marker - 8, header, entries


def contents(data, entry):
    _, start, end, size, packed, _ = entry
    body = data[start:end]
    if packed:
        body = zlib.decompress(body, -15)
    require(len(body) == size)
    return body


def compress_for_legacy(raw):
    # 1.1.2 requires the entire window to be a single valid Deflate stream.
    # Trailing padding is rejected. Vary the dictionary reset point to fit
    # the current assembly without changing any decompressed bytes.
    for split in range(0, len(raw), 64):
        encoder = zlib.compressobj(9, zlib.DEFLATED, -15)
        prefix = encoder.compress(raw[:split]) + encoder.flush(zlib.Z_FULL_FLUSH) if split else b''
        packed = prefix + encoder.compress(raw[split:]) + encoder.flush()
        if len(packed) == LIMIT:
            return packed
    raise ValueError('No exact Deflate stream for 1.1.2. Check the SDK and zlib versions before publishing.')


def arrange(data):
    pointer, header, entries = manifest(data)
    require(min(e[1] for e in entries.values()) <= OFFSET and OFFSET + LIMIT <= header)
    raw = contents(data, entries[PIPES])
    require(len(raw) == RAW)
    if entries[PIPES][1] == OFFSET and entries[PIPES][4] == LIMIT:
        return data

    # Keep the new DLL byte-identical. The SDK's default compressed stream
    # can be slightly larger than the buffer allocated by the old reader.
    packed = compress_for_legacy(raw)
    payload = bytearray(data[:header])
    index = bytearray(data[header:])
    for name, (pos, start, end, _, compressed, kind) in entries.items():
        if name != PIPES and (end <= OFFSET or start >= OFFSET + LIMIT):
            continue
        # Never move config/deps entries referenced directly by the header.
        require(kind == 1 and compressed)
        payload[start:end] = bytes(end - start)
        if name == PIPES:
            struct.pack_into('<Q', index, pos, OFFSET)
            struct.pack_into('<Q', index, pos + 16, len(packed))
        else:
            struct.pack_into('<Q', index, pos, len(payload))
            payload.extend(data[start:end])
    payload[OFFSET : OFFSET + len(packed)] = packed
    struct.pack_into('<Q', payload, pointer, len(payload))
    result = bytes(payload + index)

    # Check every logical file, plus the old updater's exact read window.
    updated = manifest(result)[2]
    require(entries.keys() == updated.keys())
    for name, old in entries.items():
        require(contents(data, old) == contents(result, updated[name]))
    decoder = zlib.decompressobj(-15)
    require(decoder.decompress(result[OFFSET : OFFSET + LIMIT]) == raw and decoder.eof and not decoder.unused_data)
    return result


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('backend', type=Path)
    path = parser.parse_args().backend
    result = arrange(path.read_bytes())
    path.write_bytes(result)
    print('Verified Linux 1.1.2 pipe compatibility and all uncompressed bundle entries.')
