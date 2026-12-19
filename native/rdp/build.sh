#!/usr/bin/env bash
# Standalone RDP worker for native development packages. No system installation.
set -euo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
out="${1:?Pass the destination directory containing Organizer.Backend}"
python="${PYTHON_BIN:-python3}"
"$python" "$here/../scripts/collect-licenses.py" --check-locks
suffix=
platform=()
case "$(uname -s)" in
  MINGW*|MSYS*|UCRT*)
    suffix=.exe
    platform=(-DWIN32_LEAN_AND_MEAN -DUNICODE -D_UNICODE -DNONAMELESSUNION -lws2_32 -lcrypt32)
    ;;
esac
pkg-config --print-errors --exists 'freerdp3 >= 3.33.0' 'winpr3 >= 3.33.0'
mkdir -p "$out"
# Let pkg-config quote paths (a Homebrew prefix can contain spaces).
"$python" - "$here/itop-rdp.c" "$out/itop-rdp$suffix" ${platform[@]+"${platform[@]}"} <<'PY'
import os, shlex, subprocess, sys
source, dest, *platform = sys.argv[1:]
packages = ['freerdp3', 'winpr3']
if subprocess.call(['pkg-config', '--exists', 'freerdp-client3 >= 3.33.0']) == 0:
    packages.insert(0, 'freerdp-client3')
    platform.append('-DITOP_RDP_DISP')
def pkg(flag):
    return shlex.split(subprocess.check_output(['pkg-config', flag, *packages], text=True))
subprocess.run([*shlex.split(os.environ.get('CC', 'cc')), '-std=gnu11', '-O2', '-Wall',
                *pkg('--cflags'), source, '-o', dest, *pkg('--libs'), *platform], check=True)
PY
