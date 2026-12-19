#!/usr/bin/env bash
# Build the portable macOS worker offline from the same sources as Linux/Windows.
set -euo pipefail
export LC_ALL=C
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
inputs=$(cd -- "${1:?Pass the RDP source archive directory}" && pwd -P)
mkdir -p "${2:?Pass the staging directory}"
out=$(cd -- "$2" && pwd -P)
python="$("${PYTHON_BIN:-python3}" -c 'import sys; print(sys.executable)')"
jobs="${JOBS:-6}"
arch="${ITOP_MAC_ARCH:-$(uname -m)}"
case "$(uname -s)-$arch" in
  Darwin-arm64) target=darwin64-arm64-cc ;;
  Darwin-x86_64) target=darwin64-x86_64-cc ;;
  *) echo 'Der portable RDP-Build benötigt macOS auf Apple Silicon oder Intel.' >&2; exit 1 ;;
esac
for tool in cmake ninja perl make openssl; do
  command -v "$tool" >/dev/null || { echo "RDP-Build benötigt $tool." >&2; exit 1; }
done
MACOSX_DEPLOYMENT_TARGET=$("$python" - "$here/../backend/Organizer.Backend.csproj" <<'PY'
import sys, xml.etree.ElementTree as ET
print(ET.parse(sys.argv[1]).findtext('.//MacMinimumSystemVersion'))
PY
)
export MACOSX_DEPLOYMENT_TARGET
# OpenSSL's makefiles require a path without spaces.
work=$(mktemp -d /private/tmp/itop-rdp.XXXXXXXX)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
cp "$inputs/FreeRDP-3.34.2.tar.gz" "$inputs/openssl-3.5.10.tar.gz" .
grep -E '  (FreeRDP-3\.34\.2|openssl-3\.5\.10)\.tar\.gz$' "$here/windows-inputs.sha256" > checksums
test "$(wc -l < checksums)" -eq 2
shasum -a 256 -c checksums
mkdir src ssl
tar -xzf FreeRDP-3.34.2.tar.gz --strip-components=1 -C src
tar -xzf openssl-3.5.10.tar.gz --strip-components=1 -C ssl
patch -t -F 0 -p1 -d src < "$here/freerdp-3.34.2-rdg-close.patch"

# Use /etc/ssl/cert.pem on the target Mac, without plugin or Homebrew paths.
echo 'Baue OpenSSL 3.5.10 für macOS …'
(cd ssl && perl Configure "$target" no-shared no-module no-tests no-dso no-autoload-config \
  --openssldir=/etc/ssl --prefix=/usr && make -s -j"$jobs" build_libs) > ssl.log 2>&1 || { cat ssl.log >&2; exit 1; }

echo 'Baue FreeRDP und WinPR 3.34.2 …'
channels=()
for f in src/channels/*/ChannelOptions.cmake; do
  name=$(basename "$(dirname "$f")")
  case "$name" in disp|drdynvc) continue;; esac
  channels+=("-DCHANNEL_$(echo "$name" | tr a-z A-Z)=OFF")
done
cmake -S src -B bld -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DWITH_OPENSSL=ON \
  -DCMAKE_OSX_ARCHITECTURES="$arch" \
  -DOPENSSL_INCLUDE_DIR="$work/ssl/include" -DOPENSSL_SSL_LIBRARY="$work/ssl/libssl.a" \
  -DOPENSSL_CRYPTO_LIBRARY="$work/ssl/libcrypto.a" \
  -DWITH_CLIENT=OFF -DWITH_CLIENT_COMMON=ON -DWITH_SERVER=OFF -DWITH_SERVER_INTERFACE=OFF \
  -DWITH_CHANNELS=ON -DWITH_CLIENT_CHANNELS=ON -DCHANNEL_DRDYNVC_CLIENT=ON -DCHANNEL_DISP_CLIENT=ON \
  -DWITH_SHADOW=OFF -DWITH_AAD=OFF -DWITH_JSON_DISABLED=ON -DWITH_URIPARSER=OFF \
  -DWITH_KRB5=OFF -DWITH_FFMPEG=OFF -DWITH_SWSCALE=OFF -DWITH_SMARTCARD_EMULATE=OFF \
  -DWITH_WINPR_TOOLS=OFF -DWITH_SAMPLE=OFF -DWITH_MANPAGES=OFF -DUSE_UNWIND=OFF \
  -DWITH_CUPS=OFF -DWITH_X11=OFF -DWITH_WAYLAND=OFF -DWITH_FUSE=OFF \
  -DWITH_ALSA=OFF -DWITH_PULSE=OFF -DWITH_CAIRO=OFF -DWITH_OPUS=OFF \
  -DWITH_MACAUDIO=OFF -DWITH_APPLE_VIDEOTOOLBOX=OFF -DWITH_PCSC=OFF \
  -DWITH_UNICODE_BUILTIN=ON -DWITH_SMARTCARD_PCSC=OFF -DWITH_PKCS11=OFF -DWITH_GSSAPI=OFF \
  -DWITH_JPEG=OFF -DBUILD_TESTING=OFF "${channels[@]}" > config.log 2>&1 || { cat config.log >&2; exit 1; }
cmake --build bld --target freerdp-client --parallel "$jobs" > compile.log 2>&1 || { cat compile.log >&2; exit 1; }

flags=(-arch "$arch" -std=gnu11 -O2 -Wno-deprecated-declarations -Wl,-dead_strip
  -Ibld/include -Isrc/include -Ibld/winpr/include -Isrc/winpr/include -Issl/include)
libs=(bld/client/common/libfreerdp-client3.a bld/libfreerdp/libfreerdp3.a
  bld/winpr/libwinpr/libwinpr3.a ssl/libssl.a ssl/libcrypto.a -lz -framework CoreFoundation -framework Security)
# Exercise the patched HTTP and WebSocket code with an ephemeral certificate.
cc "${flags[@]}" -Isrc/libfreerdp/core/gateway -Isrc/libfreerdp -Isrc \
  "$here/test_gateway.c" -o probe "${libs[@]}"
openssl req -new -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes \
  -subj /CN=rdgw.test -addext subjectAltName=DNS:rdgw.test -days 1 -out cert -keyout key
WLOG_LEVEL=OFF "$python" -c 'import subprocess; subprocess.run(["./probe", "cert", "key"], timeout=10, check=True)'
cc "${flags[@]}" -Wall -DITOP_RDP_DISP "$here/itop-rdp.c" -o itop-rdp "${libs[@]}"
strip -x itop-rdp
test "$(lipo -archs itop-rdp)" = "$arch"
codesign --force --sign - itop-rdp
./itop-rdp --check-runtime
"$python" "$here/test_tls.py" --worker ./itop-rdp
{
  echo 'IT-Organizer Pro macOS RDP worker (MIT)'
  echo 'FreeRDP and WinPR 3.34.2 (Apache-2.0)'
  echo 'https://github.com/FreeRDP/FreeRDP/tree/f7bb5b712d625c4213db35ec2b3d2688cf971ff7'
  echo 'IT-Organizer Pro modifies libfreerdp/core/gateway/rdg.c, http.c and websocket.c to bound gateway setup responses and close RD Gateway channels and HTTP streams.'
  cat src/LICENSE
  printf '\nWinPR Unicode conversion (winpr/libwinpr/crt/unicode_builtin.c)\n'
  sed -n '1,/[*]\//p' src/winpr/libwinpr/crt/unicode_builtin.c
  printf '\nOpenSSL 3.5.10 (Apache-2.0)\nhttps://github.com/openssl/openssl/releases/tag/openssl-3.5.10\n'
  cat ssl/LICENSE.txt
} > RDP-NOTICES.txt
install -m 755 itop-rdp "$out/itop-rdp"
install -m 644 RDP-NOTICES.txt "$out/RDP-NOTICES.txt"
