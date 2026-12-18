#!/usr/bin/env bash
# Build the embedded Linux worker from reviewed inputs, without network access.
set -euo pipefail
export LC_ALL=C TZ=UTC SOURCE_DATE_EPOCH=1796083200
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
inputs=$(realpath -e -- "${1:?Pass the verified source archive directory}")
out=$(realpath -m -- "${2:?Pass the staging directory}")
python3 "$here/../scripts/collect-licenses.py" --check-locks
T=$(mktemp -d)
trap 'rm -rf -- "$T"' EXIT
cd "$T"
mkdir -p src ssl
# Verify private copies before extracting them. Use the same two source hashes
# as the Windows module. The OpenSSL source provides only Linux ABI headers.
cp -- "$inputs"/{FreeRDP-3.34.2,openssl-3.5.10}.tar.gz .
grep -E '  (FreeRDP-3\.34\.2|openssl-3\.5\.10)\.tar\.gz$' "$here/windows-inputs.sha256" > checksums
test "$(wc -l < checksums)" -eq 2
sha256sum --strict -c checksums
tar -xzf FreeRDP-3.34.2.tar.gz --strip-components=1 -C src
tar -xzf openssl-3.5.10.tar.gz --strip-components=1 -C ssl
patch --batch --fuzz=0 -p1 -d src < "$here/freerdp-3.34.2-rdg-close.patch"
jobs=${JOBS:-6}
(cd ssl && perl Configure linux-x86_64 no-tests && make -j"$jobs" build_generated)
src=$T/src
build=$T/bld
# Bind to the system SSL 3 ABI even on builders with a newer default SDK.
ssl=$(realpath -e -- "$(cc -print-file-name=libssl.so.3)")
crypto=$(realpath -e -- "$(cc -print-file-name=libcrypto.so.3)")
channels=()
for f in "$src"/channels/*/ChannelOptions.cmake; do
  name=$(basename "$(dirname "$f")")
  case "$name" in disp|drdynvc) continue;; esac
  channels+=("-DCHANNEL_${name^^}=OFF")
done
cmake -S "$src" -B "$build" -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DWITH_OPENSSL=ON \
  -DOPENSSL_INCLUDE_DIR="$PWD/ssl/include" -DOPENSSL_SSL_LIBRARY="$ssl" -DOPENSSL_CRYPTO_LIBRARY="$crypto" \
  -DWITH_CLIENT=OFF -DWITH_CLIENT_COMMON=ON -DWITH_SERVER=OFF -DWITH_SERVER_INTERFACE=OFF \
  -DWITH_CHANNELS=ON -DWITH_CLIENT_CHANNELS=ON -DCHANNEL_DRDYNVC_CLIENT=ON -DCHANNEL_DISP_CLIENT=ON \
  -DWITH_SHADOW=OFF -DWITH_AAD=OFF -DWITH_JSON_DISABLED=ON -DWITH_URIPARSER=OFF \
  -DWITH_KRB5=OFF -DWITH_FFMPEG=OFF -DWITH_SWSCALE=OFF -DWITH_SMARTCARD_EMULATE=OFF \
  -DWITH_WINPR_TOOLS=OFF -DWITH_SAMPLE=OFF -DWITH_MANPAGES=OFF -DUSE_UNWIND=OFF \
  -DWITH_CUPS=OFF -DWITH_X11=OFF -DWITH_WAYLAND=OFF -DWITH_FUSE=OFF \
  -DWITH_ALSA=OFF -DWITH_PULSE=OFF -DWITH_CAIRO=OFF -DWITH_SSE2=ON -DWITH_OPUS=OFF \
  -DWITH_UNICODE_BUILTIN=ON -DWITH_SMARTCARD_PCSC=OFF -DWITH_PKCS11=OFF -DWITH_OSS=OFF -DWITH_SYSTEMD=OFF -DWITH_GSSAPI=OFF -DWITH_JPEG=OFF \
  -DBUILD_TESTING=OFF "${channels[@]}"
cmake --build "$build" --target freerdp-client --parallel "$jobs"

# Only the two channels selected above are compiled. Exercise the actual
# patched HTTP and WebSocket objects from these archives before packaging.
flags=(-std=gnu11 -O2 -Wno-deprecated-declarations -ffunction-sections -fdata-sections
  -Wl,--gc-sections -Wl,-z,relro,-z,now,-z,noexecstack -fPIE -pie
  -Ibld/include -Isrc/include -Ibld/winpr/include -Isrc/winpr/include -Issl/include)
libs=(-Wl,--start-group bld/client/common/libfreerdp-client3.a bld/libfreerdp/libfreerdp3.a
  bld/winpr/libwinpr/libwinpr3.a -Wl,--end-group -l:libssl.so.3 -l:libcrypto.so.3 -lz -pthread -lm -ldl)
cc "${flags[@]}" -Isrc/libfreerdp/core/gateway -Isrc/libfreerdp -Isrc \
   "$here/test_gateway.c" -o probe "${libs[@]}"
openssl req -new -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -noenc \
   -subj /CN=rdgw.test -addext subjectAltName=DNS:rdgw.test -days 1 -out cert -keyout key
WLOG_LEVEL=OFF timeout 10 ./probe cert key
cc "${flags[@]}" -Wall -DITOP_RDP_DISP "$here/itop-rdp.c" -o itop-rdp "${libs[@]}"
strip --strip-unneeded itop-rdp
LD_BIND_NOW=1 ./itop-rdp --check-runtime
{
    printf '\nIT Organizer Pro Linux RDP worker (MIT)\nFreeRDP and WinPR 3.34.2 (Apache-2.0)\n'
    echo 'https://github.com/FreeRDP/FreeRDP/tree/f7bb5b712d625c4213db35ec2b3d2688cf971ff7'
    echo 'IT Organizer Pro modifies libfreerdp/core/gateway/rdg.c, http.c and websocket.c to bound gateway setup responses and close RD Gateway channels and HTTP streams.'
    cat src/LICENSE
    printf '\nWinPR Unicode conversion (winpr/libwinpr/crt/unicode_builtin.c)\n'
    sed -n '1,/[*]\//p' src/winpr/libwinpr/crt/unicode_builtin.c
    printf '\nOpenSSL 3 ABI headers (3.5.10, Apache-2.0)\nhttps://github.com/openssl/openssl/releases/tag/openssl-3.5.10\n'
    cat ssl/LICENSE.txt
    printf '\nOpenSSL, zlib and glibc runtime libraries are supplied by the operating system.\n'
} > RDP-NOTICES.txt
grep -q 'Copyright 2001-2004 Unicode' RDP-NOTICES.txt
install -Dm755 itop-rdp "$out/itop-rdp"
install -m644 RDP-NOTICES.txt "$out/"
