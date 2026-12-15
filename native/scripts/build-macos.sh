#!/usr/bin/env bash
# Build a self-contained app for the current Mac, using the CI packaging rules.
set -euo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
if [[ "$(uname -s)" != Darwin ]]; then
  echo 'Dieser Build benötigt macOS und die Xcode Command Line Tools.' >&2
  exit 1
fi
case "$(uname -m)" in
  arm64) PLATFORM=macos-arm64; RID=osx-arm64 ;;
  x86_64) PLATFORM=macos-x64; RID=osx-x64 ;;
  *) echo 'Nicht unterstützte Mac-Architektur.' >&2; exit 1 ;;
esac
DOTNET_BIN="${DOTNET_BIN:-$HOME/.local/share/it-organizer-dev/dotnet/dotnet}"
if [[ ! -x "$DOTNET_BIN" ]]; then DOTNET_BIN=dotnet; fi
CARGO_BIN="${CARGO_BIN:-$HOME/.cargo/bin/cargo}"
if [[ ! -x "$CARGO_BIN" ]]; then CARGO_BIN=cargo; fi
PYTHON_BIN="${PYTHON_BIN:-python3}"
if ! "$PYTHON_BIN" -c 'import tomllib' 2>/dev/null; then
  echo 'Python ab 3.11 benötigt. PYTHON_BIN auf einen passenden Python-Pfad setzen.' >&2
  exit 1
fi
export PYTHON_BIN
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
    -p:PublishSingleFile=true -p:EnableCompressionInSingleFile=true \
    -p:DebugType=None -p:DebugSymbols=false -o "$STAGING/publish"
)
if [[ "${ITOP_RDP:-0}" == 1 ]]; then
  bash "$ROOT/native/rdp/build.sh" "$STAGING/publish"
fi
"$CARGO_BIN" build --locked --release --manifest-path "$ROOT/native/frontend/Cargo.toml"
"$CARGO_BIN" build --locked --release --manifest-path "$ROOT/native/migration/Cargo.toml"
ITOP_PUBLISH_ASSETS="$STAGING/source/native/backend/obj/project.assets.json" \
"$PYTHON_BIN" "$ROOT/native/scripts/package-ci.py" "$PLATFORM" \
  --output-root "$STAGING/package" --publish-dir "$STAGING/publish"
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
