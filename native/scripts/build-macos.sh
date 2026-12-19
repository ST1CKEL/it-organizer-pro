#!/usr/bin/env bash
# Build a self-contained app. For Intel on Apple Silicon use ITOP_MAC_ARCH=x86_64,
# rustup target add x86_64-apple-darwin and Rosetta for the package tests.
set -euo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
if [[ "$(uname -s)" != Darwin ]]; then
  echo 'Dieser Build benötigt macOS und die Xcode Command Line Tools.' >&2
  exit 1
fi
export ITOP_MAC_ARCH="${ITOP_MAC_ARCH:-$(uname -m)}"
case "$ITOP_MAC_ARCH" in
  arm64) PLATFORM=macos-arm64; RID=osx-arm64; RUST_TARGET=aarch64-apple-darwin ;;
  x86_64) PLATFORM=macos-x64; RID=osx-x64; RUST_TARGET=x86_64-apple-darwin ;;
  *) echo 'Nicht unterstützte Mac-Architektur.' >&2; exit 1 ;;
esac
if [[ $# -eq 1 && "$1" == --stable-candidate ]]; then
  if [[ "${ITOP_RDP:-auto}" == 0 || -z "${ITOP_RDP_INPUTS:-}" ]]; then
    echo 'Stabile Mac-Pakete benötigen das portable RDP-Modul. ITOP_RDP_INPUTS auf das Verzeichnis mit den Quellarchiven setzen.' >&2
    exit 2
  fi
elif [[ $# -gt 0 ]]; then
  echo "Usage: $0 [--stable-candidate]" >&2
  exit 2
fi
if [[ -z "${DOTNET_BIN:-}" && -x "$HOME/.local/share/it-organizer-dev/dotnet/dotnet" ]]; then
  DOTNET_BIN="$HOME/.local/share/it-organizer-dev/dotnet/dotnet"
fi
if [[ -z "${CARGO_BIN:-}" && -x "$HOME/.cargo/bin/cargo" ]]; then
  CARGO_BIN="$HOME/.cargo/bin/cargo"
fi
DOTNET_BIN="${DOTNET_BIN:-dotnet}"
export CARGO_BIN="${CARGO_BIN:-cargo}"
# Xcode may provide an older python3 even when Homebrew's python3.X is installed.
if [[ -z "${PYTHON_BIN:-}" ]]; then
  for candidate in python3 python3.15 python3.14 python3.13 python3.12 python3.11; do
    if "$candidate" -c 'import tomllib' 2>/dev/null; then
      PYTHON_BIN="$candidate"
      break
    fi
  done
fi
if [[ -z "${PYTHON_BIN:-}" ]] || ! "$PYTHON_BIN" -c 'import tomllib' 2>/dev/null; then
  echo 'Python ab 3.11 benötigt. PYTHON_BIN auf einen passenden Python-Pfad setzen.' >&2
  exit 1
fi
PYTHON_BIN="$("$PYTHON_BIN" -c 'import sys; print(sys.executable)')"
export PYTHON_BIN
if ! command -v "$DOTNET_BIN" >/dev/null || ! (cd -- "$ROOT" && "$DOTNET_BIN" --version >/dev/null); then
  echo 'Das in global.json festgelegte .NET SDK fehlt. DOTNET_BIN auf die passende dotnet-Datei setzen.' >&2
  exit 1
fi
if ! command -v "$CARGO_BIN" >/dev/null; then
  echo 'Rust mit Cargo fehlt. CARGO_BIN auf die passende cargo-Datei setzen.' >&2
  exit 1
fi
"$PYTHON_BIN" "$ROOT/native/scripts/collect-licenses.py" --check-locks
# A synced Documents folder can continuously reattach FinderInfo to .app
# directories. Keep runnable bundles outside file-provider-managed folders.
SOURCE_REVISION="$(git -C "$ROOT" rev-parse --short HEAD)"
OUTPUT_ROOT="${ITOP_OUTPUT_ROOT:-$HOME/Library/Developer/IT-Organizer-Pro/builds/$SOURCE_REVISION}"
mkdir -p "$OUTPUT_ROOT"
OUTPUT_ROOT="$(cd -- "$OUTPUT_ROOT" && pwd)"
if [[ -e "$OUTPUT_ROOT/$PLATFORM" || -e "$OUTPUT_ROOT/$PLATFORM.zip" ]]; then
  echo "Ausgabe existiert bereits. Mit ITOP_OUTPUT_ROOT einen neuen Ausgabeordner wählen: $OUTPUT_ROOT" >&2
  exit 1
fi
DOTNET_BIN="$("$PYTHON_BIN" -c 'from pathlib import Path; import sys; print(Path(sys.argv[1]).resolve(strict=True))' "$(command -v "$DOTNET_BIN")")"
export DOTNET_BIN DOTNET_ROOT="${DOTNET_BIN%/*}" DOTNET_CLI_TELEMETRY_OPTOUT=1
STAGING="$(mktemp -d)"
STAGING="$(cd -- "$STAGING" && pwd -P)"
trap 'rm -rf -- "$STAGING"' EXIT
# Runtime-specific .NET restore expands the lockfiles. Keep those changes and
# intermediate files in staging, away from the checkout and development tests.
"$PYTHON_BIN" - "$ROOT" "$STAGING" <<'PY'
import pathlib, shutil, sys
root, staging = map(pathlib.Path, sys.argv[1:])
for folder in ['backend', 'team']:
    shutil.copytree(root / 'native' / folder, staging / 'source/native' / folder,
                    ignore=shutil.ignore_patterns('bin', 'obj', 'target', '__pycache__'))
for name in ['version.txt', 'linux-version.txt']:
    shutil.copyfile(root / 'native' / name, staging / 'source/native' / name)
PY
PROJECT="$STAGING/source/native/backend/Organizer.Backend.csproj"
(
  cd -- "$ROOT" # Resolve the SDK from this project’s global.json.
  "$DOTNET_BIN" restore "$PROJECT" --locked-mode
  "$DOTNET_BIN" publish "$PROJECT" \
    -c Release -r "$RID" --self-contained true \
    -p:RuntimeFrameworkVersion=10.0.16 \
    -p:PublishSingleFile=true -p:EnableCompressionInSingleFile=true \
    -p:DebugType=None -p:DebugSymbols=false -o "$STAGING/publish"
)
package_args=("$PLATFORM" --output-root "$STAGING/package" --publish-dir "$STAGING/publish" "$@")
case "${ITOP_RDP:-auto}" in
  0) ;;
  1|auto)
    if [[ -n "${ITOP_RDP_INPUTS:-}" ]]; then
      bash "$ROOT/native/rdp/build-macos.sh" "$ITOP_RDP_INPUTS" "$STAGING/publish"
      package_args+=(--macos-portable-rdp)
    elif [[ "${ITOP_RDP:-auto}" == 1 ]]; then
      bash "$ROOT/native/rdp/build.sh" "$STAGING/publish"
    fi
    ;;
  *) echo 'ITOP_RDP muss 0, 1 oder auto sein.' >&2; exit 2 ;;
esac
if [[ "$ITOP_MAC_ARCH" == "$(uname -m)" ]]; then
  "$CARGO_BIN" build --locked --release --manifest-path "$ROOT/native/frontend/Cargo.toml"
  "$CARGO_BIN" build --locked --release --manifest-path "$ROOT/native/migration/Cargo.toml"
else
  # Keep both architectures' Cargo outputs separate and expose only this
  # target's release directories to the native packaging layout.
  for project in frontend migration; do
    src="$ROOT/native/$project"
    "$CARGO_BIN" build --locked --release --manifest-path "$src/Cargo.toml" --target "$RUST_TARGET" --target-dir "$src/target"
    mkdir -p "$STAGING/rust/native/$project/target"
    ln -s "$src/target/$RUST_TARGET/release" "$STAGING/rust/native/$project/target/release"
  done
  package_args+=(--rust-root "$STAGING/rust")
fi
ITOP_PUBLISH_ASSETS="$STAGING/source/native/backend/obj/project.assets.json" \
"$PYTHON_BIN" "$ROOT/native/scripts/package-ci.py" "${package_args[@]}"
contents="$STAGING/package/$PLATFORM/IT-Organizer Pro.app/Contents"
for binary in "$contents"/MacOS/* "$contents"/Frameworks/*.dylib; do
  if [[ "$(lipo -archs "$binary")" != "$ITOP_MAC_ARCH" ]]; then
    echo "Unerwartete Prozessorarchitektur: $binary" >&2
    exit 1
  fi
done
"$PYTHON_BIN" "$ROOT/native/tests/release_smoke.py" --platform "$PLATFORM" --output-root "$STAGING/package"
# The package is complete and its ad-hoc signature verified before delivery.
mv -- "$STAGING/package/$PLATFORM" "$OUTPUT_ROOT/$PLATFORM"
mv -- "$STAGING/package/$PLATFORM.zip" "$OUTPUT_ROOT/$PLATFORM.zip"
# File providers can add Finder metadata when the app enters Documents. These
# generated-bundle attributes are incompatible with strict code verification.
# Leave quarantine, provenance and all other extended attributes untouched.
"$PYTHON_BIN" - "$OUTPUT_ROOT/$PLATFORM/IT-Organizer Pro.app" <<'PY'
import pathlib, subprocess, sys
app = pathlib.Path(sys.argv[1])
for path in [app, *app.rglob('*')]:
    attributes = subprocess.check_output(['xattr', str(path)], text=True).splitlines()
    for attribute in ['com.apple.FinderInfo', 'com.apple.ResourceFork']:
        if attribute in attributes:
            subprocess.run(['xattr', '-d', attribute, str(path)], check=True)
PY
codesign --verify --deep --strict "$OUTPUT_ROOT/$PLATFORM/IT-Organizer Pro.app"
(cd -- "$OUTPUT_ROOT" && shasum -a 256 "$PLATFORM.zip" > "$PLATFORM.zip.sha256")
echo "App: $OUTPUT_ROOT/$PLATFORM/IT-Organizer Pro.app"
echo "ZIP: $OUTPUT_ROOT/$PLATFORM.zip"
