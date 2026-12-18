#!/usr/bin/env bash
# On Linux with matching FreeRDP development headers, test the Windows
# gateway patch before cross-compilation, without a network or credentials.
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
inputs=$(realpath -e -- "${1:?Pass the Windows build input directory}")
version=3.34.2
pkg-config --print-errors --exists "freerdp3 = $version" "winpr3 = $version" openssl
tmp=$(mktemp -d)
trap 'rm -r -- "$tmp"' EXIT
cd "$inputs"
grep -F "  FreeRDP-$version.tar.gz" "$here/windows-inputs.sha256" | sha256sum --strict -c -
tar -xzf "FreeRDP-$version.tar.gz" -C "$tmp" --strip-components=1
patch --batch --fuzz=0 -p1 -d "$tmp" < "$here/freerdp-3.34.2-rdg-close.patch"
gateway="$tmp/libfreerdp/core/gateway"
read -r -a cflags <<< "$(pkg-config --cflags freerdp3 winpr3 openssl)"
read -r -a libs <<< "$(pkg-config --libs freerdp3 winpr3 openssl)"
cc -std=gnu11 -ffunction-sections -fdata-sections -Wl,--gc-sections \
  -I"$gateway" -I"$tmp/libfreerdp" -I"$tmp" "${cflags[@]}" \
  "$here/test_gateway.c" "$gateway"/{http,websocket}.c -o "$tmp/probe" "${libs[@]}" -pthread
# The TLS peers share only memory BIOs. Trust just this temporary test certificate.
openssl req -new -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -noenc \
  -subj /CN=rdgw.test -addext subjectAltName=DNS:rdgw.test -days 1 \
  -out "$tmp/rdgw.crt" -keyout "$tmp/rdgw.key"
# Expected error codes are injected deliberately and asserted by the probe.
WLOG_LEVEL=OFF timeout 10 "$tmp/probe" "$tmp/rdgw.crt" "$tmp/rdgw.key"
