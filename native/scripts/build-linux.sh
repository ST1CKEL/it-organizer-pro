#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
DOTNET_BIN="${DOTNET_BIN:-dotnet}"
if ! command -v "$DOTNET_BIN" >/dev/null 2>&1; then
  DOTNET_BIN="$HOME/.local/share/it-organizer-dev/dotnet/dotnet"
fi
export DOTNET_CLI_TELEMETRY_OPTOUT=1
OUT="$ROOT/native/output/linux/IT-Organizer-Pro"
mkdir -p "$OUT"
"$DOTNET_BIN" publish "$ROOT/native/backend/Organizer.Backend.csproj" -c Release -r linux-x64 --self-contained true -p:PublishSingleFile=true -p:EnableCompressionInSingleFile=true -p:DebugType=None -p:DebugSymbols=false -o "$OUT"
if [[ -f "$OUT/Organizer.Backend.pdb" ]]; then rm -- "$OUT/Organizer.Backend.pdb"; fi
cargo build --locked --release --manifest-path "$ROOT/native/frontend/Cargo.toml"
cargo build --locked --release --manifest-path "$ROOT/native/migration/Cargo.toml"
install -m 755 "$ROOT/native/frontend/target/release/it-organizer-native" "$OUT/IT-Organizer-Pro"
install -m 755 "$ROOT/native/migration/target/release/itop-legacy-import" "$OUT/itop-legacy-import"
install -m 644 "$ROOT/assets/stickelbroeck-mark.png" "$OUT/icon.png"
install -m 644 "$ROOT/native/README.md" "$OUT/LIESMICH.md"
mkdir -p "$OUT/licenses"
cp "$ROOT/assets/fonts/LICENSE" "$OUT/licenses/RedHatText-LICENSE"
cp "$ROOT/assets/fonts/SourceCodePro-LICENSE.md" "$OUT/licenses/SourceCodePro-LICENSE.md"
cat > "$OUT/install-launcher.sh" <<'LAUNCHER'
#!/usr/bin/env bash
set -euo pipefail
APP_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
python3 - "$APP_DIR" <<'PY'
import os,pathlib,sys
app=pathlib.Path(sys.argv[1])
folder=pathlib.Path(os.environ.get('XDG_DATA_HOME',pathlib.Path.home()/'.local/share'))/'applications'
folder.mkdir(parents=True,exist_ok=True)
# Desktop Exec escaping is deliberately independent of shell escaping.
def quote(value): return '"'+str(value).replace('\\','\\\\').replace('"','\\"').replace('`','\\`').replace('$','\\$').replace('%','%%')+'"'
(folder/'de.stickelbroeck.itorganizer.native.desktop').write_text('[Desktop Entry]\nType=Application\nName=IT-Organizer Pro Native\nComment=Server, Zugänge und Dokumentation\nExec='+quote(app/'IT-Organizer-Pro')+'\nIcon='+str(app/'icon.png')+'\nTerminal=false\nCategories=Utility;Development;\n')
print('Anwendungsmenü-Eintrag angelegt. Diesen Programmordner an seinem Platz lassen.')
PY
LAUNCHER
chmod 755 "$OUT/install-launcher.sh"
python3 "$ROOT/native/scripts/collect-licenses.py" "$OUT/licenses/THIRD-PARTY-NOTICES.txt"
tar -C "$(dirname "$OUT")" -czf "$ROOT/native/output/IT-Organizer-Pro-1.0.0-linux-x64.tar.gz" IT-Organizer-Pro
sha256sum "$ROOT/native/output/IT-Organizer-Pro-1.0.0-linux-x64.tar.gz" > "$ROOT/native/output/IT-Organizer-Pro-1.0.0-linux-x64.tar.gz.sha256"
