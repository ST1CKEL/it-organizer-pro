#!/usr/bin/env bash
# Cross-build the reviewed Windows x64 module on Fedora. See PROVENANCE.md.
set -euo pipefail
export LC_ALL=C TZ=UTC SOURCE_DATE_EPOCH=1796083200
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
inputs=$(realpath -e -- "${1:?Pass the directory of verified source archives and RPMs}")
dest=$(realpath -m -- "${2:?Pass a new directory for the module}")
[[ ! -e "$dest" ]] || { echo "Expected a new output directory" >&2; exit 1; }
python3 "$here/../scripts/collect-licenses.py" --check-locks
T=$(mktemp -d)
export T
trap 'rm -r -- "$T"' EXIT
mkdir -p "$T"/{freerdp,tool,verified,stage}
mkdir -m 700 "$T/gnupg"
cd "$inputs"
sha256sum --strict -c "$here/windows-inputs.sha256"
# Verify the release subkey against the OpenSSL primary key (source page).
gpg --no-options --batch --homedir "$T/gnupg" --import pubkeys.asc
gpg --no-options --batch --homedir "$T/gnupg" --status-fd 1 \
    --verify openssl-3.5.10.tar.gz.asc openssl-3.5.10.tar.gz > "$T/verify.log"
grep -aE '^\[GNUPG:\] VALIDSIG .* B146647E45A7B33947AB226B2A2C87D161692D40$' "$T/verify.log"
while read -r _ file; do
    [[ "$file" = *.rpm ]] || continue
    rpmkeys --checksig "$file"
    # cpio may close a pipe at the archive trailer before rpm2cpio writes
    # its final padding. Keep both error statuses meaningful under pipefail.
    rpm2cpio "$file" > "$T/input.cpio"
    (cd "$T/tool" && cpio -idmu --quiet < "$T/input.cpio")
    rm "$T/input.cpio"
done < "$here/windows-inputs.sha256"
tar -xzf openssl-3.5.10.tar.gz -C "$T/verified"
tar -xzf FreeRDP-3.34.2.tar.gz --strip-components=1 -C "$T/freerdp"
patch --batch --fuzz=0 -p1 -d "$T/freerdp" < "$here/freerdp-3.34.2-rdg-close.patch"
export PATH="$T/tool/usr/bin:$PATH" LD_LIBRARY_PATH="$T/tool/usr/lib64${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
SYS="$T/tool/usr/x86_64-w64-mingw32/sys-root/mingw"
jobs=${JOBS:-6}

cd "$T/verified/openssl-3.5.10"
perl Configure mingw64 --cross-compile-prefix=x86_64-w64-mingw32- \
    --prefix='C:/Program Files/IT-Organizer-Pro' --openssldir=ssl shared \
    no-tests no-apps no-docs no-module no-dso no-autoload-config no-zlib no-comp no-makedepend \
    -O2 -Wl,--no-insert-timestamp
make -j"$jobs" build_libs
x86_64-w64-mingw32-strip --strip-unneeded lib{crypto,ssl}-3-x64.dll

# Keep absolute build paths out of the libraries and their build configuration.
cat > "$T/launch-cc" <<'CC'
#!/bin/sh
compiler=$1
shift
exec "$compiler" "-ffile-prefix-map=$T=." "$@"
CC
chmod 700 "$T/launch-cc"
cd "$T/verified"
SRC="$T/freerdp"
ssl="$PWD/openssl-3.5.10"
export PKG_CONFIG_LIBDIR="$SYS/lib/pkgconfig"
channels=()
for f in "$SRC"/channels/*/ChannelOptions.cmake; do
  name=$(basename "$(dirname "$f")")
  case "$name" in disp|drdynvc) continue;; esac
  channels+=("-DCHANNEL_${name^^}=OFF")
done
cmake -S "$SRC" -B build-rdp -G Ninja -DCMAKE_SYSTEM_NAME=Windows -DCMAKE_SYSTEM_PROCESSOR=x86_64 \
  -DCMAKE_C_COMPILER=x86_64-w64-mingw32-gcc -DCMAKE_RC_COMPILER=x86_64-w64-mingw32-windres \
  -DCMAKE_FIND_ROOT_PATH="$SYS" -DCMAKE_FIND_ROOT_PATH_MODE_PROGRAM=NEVER \
  -DCMAKE_FIND_ROOT_PATH_MODE_LIBRARY=ONLY -DCMAKE_FIND_ROOT_PATH_MODE_INCLUDE=ONLY \
  -DCMAKE_FIND_ROOT_PATH_MODE_PACKAGE=ONLY -DCMAKE_INSTALL_PREFIX=/IT-Organizer-Pro \
  -DCMAKE_C_FLAGS="-D__STDC_NO_THREADS__=1" -DCMAKE_C_COMPILER_LAUNCHER="$T/launch-cc" \
  -DCMAKE_SHARED_LINKER_FLAGS="-Wl,--no-insert-timestamp -static-libgcc" \
  -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=ON -DWITH_OPENSSL=ON \
  -DOPENSSL_INCLUDE_DIR="$ssl/include" -DSSL_EAY="$ssl/libssl.dll.a" \
  -DLIB_EAY="$ssl/libcrypto.dll.a" \
  -DWITH_CLIENT=OFF -DWITH_CLIENT_COMMON=ON -DWITH_SERVER=OFF -DWITH_SERVER_INTERFACE=OFF \
  -DWITH_CHANNELS=ON -DWITH_CLIENT_CHANNELS=ON -DCHANNEL_DRDYNVC_CLIENT=ON -DCHANNEL_DISP_CLIENT=ON \
  -DWITH_SHADOW=OFF -DWITH_AAD=OFF -DWITH_JSON_DISABLED=ON -DWITH_URIPARSER=OFF \
  -DWITH_KRB5=OFF -DWITH_FFMPEG=OFF -DWITH_SWSCALE=OFF -DWITH_SMARTCARD_EMULATE=OFF \
  -DWITH_WINPR_TOOLS=OFF -DWITH_SAMPLE=OFF -DWITH_MANPAGES=OFF -DUSE_UNWIND=OFF \
  -DBUILD_TESTING=OFF "${channels[@]}"
cmake --build build-rdp --target freerdp-client --parallel "$jobs"
cd "$here/../.."
build="$T/verified/build-rdp"
src="$T/freerdp"
x86_64-w64-mingw32-gcc -std=gnu11 -O2 -Wall -D__STDC_NO_THREADS__=1 -DWIN32_LEAN_AND_MEAN -DUNICODE -D_UNICODE -DNONAMELESSUNION -DITOP_RDP_DISP \
 -I"$build/include" -I"$src/include" -I"$build/winpr/include" -I"$src/winpr/include" -I"$T/verified/openssl-3.5.10/include" \
 -c native/rdp/itop-rdp.c -o "$T/itop-rdp.obj"
out="$T/stage"
x86_64-w64-mingw32-gcc -static-libgcc -Wl,--no-insert-timestamp -o "$out/itop-rdp.exe" "$T/itop-rdp.obj" \
  -L"$build/client/common" -L"$build/libfreerdp" -L"$build/winpr/libwinpr" \
  -lfreerdp-client3 -lfreerdp3 -lwinpr3 -lws2_32 -lcrypt32
cp "$build/client/common/libfreerdp-client3.dll" "$build/libfreerdp/libfreerdp3.dll" \
  "$build/winpr/libwinpr/libwinpr3.dll" "$out/"
x86_64-w64-mingw32-strip --strip-unneeded "$out/itop-rdp.exe" "$out"/libfreerdp*.dll "$out/libwinpr3.dll"
cp "$T/verified/openssl-3.5.10/"{libssl,libcrypto}-3-x64.dll "$out/"
cp "$SYS/bin/libwinpthread-1.dll" "$out/"
licenses="$T/tool/usr/share/licenses"
{
    printf '%s\n' 'IT-Organizer Pro | RDP for Windows x64' \
        'FreeRDP and WinPR 3.34.2 (Apache-2.0)' \
        'https://github.com/FreeRDP/FreeRDP/tree/f7bb5b712d625c4213db35ec2b3d2688cf971ff7'
    printf '%s\n' 'IT-Organizer Pro modifies libfreerdp/core/gateway/rdg.c, http.c and websocket.c to bound gateway setup responses and close RD Gateway channels and HTTP streams on cancellation or disconnect.'
    cat "$T/freerdp/LICENSE"
    printf '\n=== OpenSSL 3.5.10 (Apache-2.0) ===\nhttps://github.com/openssl/openssl/releases/tag/openssl-3.5.10\n'
    cat "$T/verified/openssl-3.5.10/LICENSE.txt"
    printf '\n=== MinGW-w64 runtime and headers 14.0.0 ===\n'
    cat "$licenses/mingw64-crt/"{COPYING,DISCLAIMER,DISCLAIMER.PD}
    printf '\n=== Winpthreads 14.0.0 ===\n'
    cat "$here/winpthreads-14.0.0-COPYING.txt"
    printf '\n=== GCC 16.2.1 runtime (GPLv3 with GCC Runtime Library Exception 3.1) ===\n'
    cat "$licenses/mingw64-libgcc/"{COPYING3,COPYING.RUNTIME}
} > "$out/RDP-NOTICES.txt"
python3 "$here/check_distribution.py" "$out/itop-rdp.exe"
mkdir -p -- "$(dirname -- "$dest")"
mv -T -- "$out" "$dest"
