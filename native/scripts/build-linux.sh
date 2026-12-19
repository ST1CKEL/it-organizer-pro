#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
python3 "$ROOT/native/scripts/collect-licenses.py" --check-locks
DOTNET_BIN="${DOTNET_BIN:-dotnet}"
if ! command -v "$DOTNET_BIN" >/dev/null 2>&1; then
  DOTNET_BIN="$HOME/.local/share/it-organizer-dev/dotnet/dotnet"
fi
DOTNET_BIN="$(realpath -- "$(command -v "$DOTNET_BIN")")"
export DOTNET_BIN DOTNET_ROOT="${DOTNET_BIN%/*}" DOTNET_CLI_TELEMETRY_OPTOUT=1
OUTPUT_ROOT="${ITOP_OUTPUT_ROOT:-$ROOT/native/output}"
STAGING="$(mktemp -d)"
trap 'rm -rf -- "$STAGING"' EXIT
OUT="$STAGING/package/IT-Organizer-Pro"
VERSION="$(<"$ROOT/native/linux-version.txt")"
SCOPE=development-build
if [[ "$#" -eq 1 && "$1" == --stable-candidate ]]; then
  SCOPE=stable-release-candidate
elif [[ "$#" -gt 0 ]]; then
  echo "Usage: $0 [--stable-candidate]" >&2
  exit 2
fi
mkdir -p "$OUT" "$OUTPUT_ROOT"
install_binary() {
  install -m 755 "$1" "$OUT/.$2.next"
  mv -f -- "$OUT/.$2.next" "$OUT/$2"
}
PROJECT="$ROOT/native/backend/Organizer.Backend.csproj"
worker_args=()
worker_dir=
# 1.1.2 accepts exactly 19 files. Ship the audited worker as a resource in
# Organizer.Backend so the existing transaction also rolls back the worker.
if [[ "$SCOPE" == stable-release-candidate ]]; then
  if [[ "${ITOP_RDP:-1}" == 0 ]]; then
    echo "Stable Linux releases require integrated RDP." >&2
    exit 2
  fi
  worker_dir="$STAGING/rdp"
  worker_args+=("-p:LinuxRdpWorker=$worker_dir/itop-rdp")
elif [[ "${ITOP_RDP:-auto}" == 1 ]] || {
    [[ "${ITOP_RDP:-auto}" == auto ]] && command -v pkg-config >/dev/null &&
    pkg-config --exists 'freerdp3 >= 3.33.0' 'winpr3 >= 3.33.0'
}; then
  worker_dir="$OUT"
fi
if [[ -n "${worker_dir:-}" ]]; then
  audit_args=()
  if [[ "$SCOPE" == stable-release-candidate ]]; then
    bash "$ROOT/native/rdp/build-linux-stable.sh" "${ITOP_RDP_INPUTS:?Pass the RDP source archive directory}" "$worker_dir"
    audit_args+=(--linux-stable)
  else
    bash "$ROOT/native/rdp/build.sh" "$worker_dir"
  fi
  python3 "$ROOT/native/rdp/check_distribution.py" "${audit_args[@]}" "$worker_dir/itop-rdp" > "$worker_dir/RDP-BUILD.json" || {
    cat "$worker_dir/RDP-BUILD.json" >&2
    exit 1
  }
fi
# Check the portable locks first. Single-file publishing adds runtime-specific dependencies.
(
  cd -- "$ROOT" # Resolve the SDK from this project’s global.json.
  "$DOTNET_BIN" restore "$PROJECT" --locked-mode
  "$DOTNET_BIN" publish "$PROJECT" -c Release -r linux-x64 --self-contained true \
    -p:RuntimeFrameworkVersion=10.0.16 "${worker_args[@]}" \
    -p:NuGetLockFilePath=obj/publish.lock.json -p:PublishSingleFile=true -p:EnableCompressionInSingleFile=true \
    -p:DebugType=None -p:DebugSymbols=false -o "$STAGING/publish"
)
install_binary "$STAGING/publish/Organizer.Backend" Organizer.Backend
if [[ "$SCOPE" == stable-release-candidate ]]; then
  python3 "$ROOT/native/scripts/linux-update-layout.py" "$OUT/Organizer.Backend"
fi
if [[ "$SCOPE" == development-build ]]; then
  install -m 644 "$ROOT/LICENSE" "$OUT/LICENSE"
  install -m 644 "$ROOT/native/linux/de.stickelbroeck.it-organizer.unlock.policy" "$OUT/"
  install -m 644 "$ROOT/native/"{PASSWORTMANAGER,TEAM-MCP}.md "$OUT/"
  mkdir -p "$OUT/rdp"
  install -m 644 "$ROOT/native/rdp/"{PROVENANCE,IMPORT}.md "$OUT/rdp/"
  sed 's|../README.md#remotedesktop-per-rdp|../LIESMICH.md#remotedesktop-per-rdp|g' "$ROOT/native/rdp/README.md" > "$OUT/rdp/README.md"
  install -Dm 644 "$ROOT/native/team/README.md" "$OUT/team/README.md"
fi
cargo build --locked --release --manifest-path "$ROOT/native/frontend/Cargo.toml"
cargo build --locked --release --manifest-path "$ROOT/native/migration/Cargo.toml"
install_binary "$ROOT/native/frontend/target/release/it-organizer-native" IT-Organizer-Pro
install_binary "$ROOT/native/migration/target/release/itop-legacy-import" itop-legacy-import
install_binary "$ROOT/native/migration/target/release/itop-key-export" itop-key-export
install_binary "$ROOT/native/migration/target/release/itop-team-crypto" itop-team-crypto
install -m 644 "$ROOT/assets/app-icon/icon-256.png" "$OUT/icon.png"
install -m 644 "$ROOT/native/README.md" "$OUT/LIESMICH.md"
# Existing Linux updaters require an exact set of archive members.
printf '\n\n## Projektlizenz\n\n' >> "$OUT/LIESMICH.md"
cat "$ROOT/LICENSE" >> "$OUT/LIESMICH.md"
install -m 644 "$ROOT/native/MANUAL-ACCEPTANCE.md" "$OUT/MANUAL-ACCEPTANCE.md"
install -m 644 "$ROOT/native/VALIDATION.md" "$OUT/VALIDATION.md"
install -m 644 "$ROOT/docs/NATIVE-1.1.0-TESTLAB.md" "$OUT/TESTLAB.md"
python3 - "$OUT/VALIDATION.md" <<'PY'
import pathlib,sys
path=pathlib.Path(sys.argv[1])
path.write_text(path.read_text().replace('../docs/NATIVE-1.1.0-TESTLAB.md','TESTLAB.md'))
PY
mkdir -p "$OUT/licenses"
cp "$ROOT/assets/fonts/LICENSE" "$OUT/licenses/RedHatText-LICENSE"
cp "$ROOT/assets/fonts/SourceCodePro-LICENSE.md" "$OUT/licenses/SourceCodePro-LICENSE.md"
cp "$ROOT/assets/fonts/UnicodeFallback-OFL.txt" "$ROOT/assets/fonts/NotoEmoji-OFL.txt" "$OUT/licenses/"
install -m 755 "$ROOT/native/scripts/install-launcher.sh" "$OUT/install-launcher.sh"
python3 "$ROOT/native/scripts/collect-licenses.py" "$OUT/licenses/THIRD-PARTY-NOTICES.txt"
if [[ "$SCOPE" == stable-release-candidate ]]; then
  cat "$worker_dir/RDP-NOTICES.txt" >> "$OUT/licenses/THIRD-PARTY-NOTICES.txt"
elif [[ -n "${worker_dir:-}" ]]; then
  cat >> "$OUT/licenses/THIRD-PARTY-NOTICES.txt" <<'NOTICE'

IT Organizer Pro Linux RDP worker (MIT, project license in LIESMICH.md)
Uses FreeRDP and WinPR (Apache-2.0), dynamically linked system libraries.
https://github.com/FreeRDP/FreeRDP
The Linux archive does not redistribute those libraries.
NOTICE
fi
install -m 644 "$ROOT/native/DESIGN-2026.md" "$OUT/DESIGN-2026.md"
install -m 644 "$ROOT/native/TEAM-ARCHITECTURE-2026.md" "$OUT/TEAM-ARCHITECTURE-2026.md"
python3 - "$ROOT" "$OUT" "$VERSION" "$SCOPE" "$STAGING" <<'PYINFO'
import pathlib,sys,json,subprocess,secrets
root=pathlib.Path(sys.argv[1]);out=pathlib.Path(sys.argv[2])
staging=pathlib.Path(sys.argv[5])
stable=sys.argv[4]=='stable-release-candidate'
requests=[dict(id=1,method='status',args={}),
          dict(id=2,method='unlock',args=dict(create=True,password=secrets.token_urlsafe(32)))]
reply=subprocess.run([out/'Organizer.Backend','--data-dir',staging/'test-workspace'],
                     input=''.join(json.dumps(r)+'\n' for r in requests),text=True,
                     check=True,capture_output=True,timeout=30)
answers={row['id']:row for row in map(json.loads,reply.stdout.splitlines()) if 'id' in row}
status=answers[1]
assert status['ok'] and status['result']['workspace']['version']==sys.argv[3], 'Backend version does not match the Linux package'
rdp=stable or (out/'itop-rdp').is_file()
if not answers[2]['ok'] or answers[2]['result']['rdpAvailable'] != rdp:
    raise SystemExit('Published backend does not match the expected RDP capabilities')
details={}
if stable:
    audit=json.loads((staging/'rdp/RDP-BUILD.json').read_text())
    report=audit['files']['itop-rdp']
    if not audit.get('linuxStable') or audit['problems'] or (out/'itop-rdp').exists():
        raise SystemExit('Expected an audited embedded worker with the RD Gateway patch')
    details=dict(rdpWorkerSha256=report['sha256'],rdpSystemLibraries=report['imports'],
                 rdpEmbeddedFreeRdp='3.34.2',rdpGatewayPatchSha256=audit['gatewayPatchSha256'])
frontend=(out/'IT-Organizer-Pro').read_bytes()
assert not any(marker in frontend for marker in [b'ITOP_UI_CLIPBOARD_TEST',b'ui-test-passphrase-only',b'ITOP_UI_TEAM_CONFIG',b'ITOP_UI_COMPARISON_CONFIG',b'ITOP_UI_LARGE_RPC_REPORT',b'ITOP_UI_SYSTEM_THEME_CONFIG']), 'UI harness must not be packaged'
commit=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip()
if stable:
    # These guides are outside the 1.1.2 update allowlist. Link to the exact
    # source revision for both shared releases and Linux-only patch releases.
    guide=out/'LIESMICH.md'
    text=guide.read_text()
    for path in ('rdp/', 'TEAM-MCP.md', 'PASSWORTMANAGER.md'):
        text=text.replace(f']({path}', f'](https://github.com/ST1CKEL/it-organizer-pro/blob/{commit}/native/{path}')
    guide.write_text(text)
modified=bool(subprocess.check_output(['git','status','--porcelain','--untracked-files=normal','--','native'],cwd=root,text=True).strip())
(out/'BUILD-INFO.json').write_text(json.dumps(dict(version=sys.argv[3],codeCommit=commit,sourceModified=modified,platform='linux-x64',completionScope=sys.argv[4],embeddedRdp=rdp,**details,completePlatformAcceptance=False,publiclyPublished=False),indent=2)+'\n')
PYINFO
ARCHIVE="$OUTPUT_ROOT/${ITOP_ARCHIVE_NAME:-IT-Organizer-Pro-$VERSION-linux-x64.tar.gz}"
# Ship matching source next to the binary. Keep the stable updater's file list unchanged.
SOURCE_NAME="$(basename "${ARCHIVE%.tar.gz}")-frontend-sources.tar.gz"
python3 "$ROOT/native/scripts/export-linux-sources.py" "$STAGING/$SOURCE_NAME"
mv -f -- "$STAGING/$SOURCE_NAME" "$OUTPUT_ROOT/$SOURCE_NAME"
(cd "$OUTPUT_ROOT" && sha256sum "$SOURCE_NAME" > "$SOURCE_NAME.sha256")
tar --owner=0 --group=0 --numeric-owner --sort=name --mode='u+rwX,go+rX,go-w' \
  -C "$(dirname "$OUT")" -czf "$ARCHIVE" IT-Organizer-Pro
(cd "$OUTPUT_ROOT" && sha256sum "$(basename "$ARCHIVE")" > "$(basename "$ARCHIVE").sha256")
# Preserve local files beside an existing installation, but never archive them.
# Replacing each generated file atomically also permits a running older binary.
python3 - "$OUT" "$OUTPUT_ROOT/linux/IT-Organizer-Pro" <<'PYCOPY'
import os,pathlib,shutil,sys,uuid
source,destination=map(pathlib.Path,sys.argv[1:])
for file in source.rglob('*'):
    if not file.is_file():continue
    target=destination/file.relative_to(source)
    target.parent.mkdir(parents=True,exist_ok=True)
    temporary=target.with_name('.'+target.name+'.next-'+uuid.uuid4().hex)
    try:
        shutil.copy2(file,temporary)
        os.replace(temporary,target)
    finally:
        temporary.unlink(missing_ok=True)
PYCOPY
