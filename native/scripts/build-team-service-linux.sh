#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
python3 "$ROOT/native/scripts/collect-licenses.py" --check-locks
DOTNET_BIN="${DOTNET_BIN:-dotnet}"
if ! command -v "$DOTNET_BIN" >/dev/null 2>&1; then
  DOTNET_BIN="$HOME/.local/share/it-organizer-dev/dotnet/dotnet"
fi
OUTPUT_ROOT="${ITOP_OUTPUT_ROOT:-$ROOT/native/output}"
STAGING="$(mktemp -d)"
trap 'rm -rf -- "$STAGING"' EXIT
OUT="$STAGING/package/IT-Organizer-Team-Service"
DOTNET_BIN="$(realpath -- "$(command -v "$DOTNET_BIN")")"
export DOTNET_BIN DOTNET_ROOT="${DOTNET_BIN%/*}" DOTNET_CLI_TELEMETRY_OPTOUT=1
PROJECT="$ROOT/native/team/service/Organizer.Team.Service.csproj"
# Check the portable locks first. Single-file publishing adds runtime-specific dependencies.
(
  cd -- "$ROOT" # Resolve the SDK from this project’s global.json.
  "$DOTNET_BIN" restore "$PROJECT" --locked-mode
  "$DOTNET_BIN" publish "$PROJECT" -c Release -r linux-x64 --self-contained true \
    -p:NuGetLockFilePath=obj/publish.lock.json -p:PublishSingleFile=true -p:EnableCompressionInSingleFile=true \
    -p:DebugType=None -p:DebugSymbols=false -o "$STAGING/published"
)
mkdir -p "$OUT/licenses" "$OUTPUT_ROOT"
install -m 755 "$STAGING/published/Organizer.Team.Service" "$OUT/IT-Organizer-Team-Service"
install -m 644 "$ROOT/LICENSE" "$OUT/LICENSE"
sed 's|../TEAM-MCP.md|TEAM-MCP.md|g' "$ROOT/native/team/README.md" > "$OUT/ARCHITEKTUR.md"
sed 's|team/README.md|ARCHITEKTUR.md|g' "$ROOT/native/TEAM-MCP.md" > "$OUT/TEAM-MCP.md"
install -m 644 "$DOTNET_ROOT/LICENSE.txt" "$OUT/licenses/DOTNET-LICENSE.txt"
install -m 644 "$DOTNET_ROOT/ThirdPartyNotices.txt" "$OUT/licenses/DOTNET-ThirdPartyNotices.txt"
python3 "$ROOT/native/scripts/collect-licenses.py" "$OUT/licenses/THIRD-PARTY-NOTICES.txt" --team-linux
cat > "$OUT/LIESMICH.md" <<'README'
# IT-Organizer Teamdienst – Linux-Entwicklungsvorschau

Separater, selbst gehosteter Dienst für gemeinsame Bestände der nativen App.
Benötigt keine installierte .NET-Laufzeit. Der normale lokale App-Bestand benötigt diesen Dienst nicht.

Im entpackten Ordner starten; einen eigenen absoluten Speicherpfad wählen:

```sh
./IT-Organizer-Team-Service --data-dir /absoluter/pfad/team-speicher --urls http://127.0.0.1:48721
```

In der App unter Arbeitsbereiche einen gemeinsamen Bereich erstellen. Als Adresse
http://127.0.0.1:48721/ verwenden. Den Initialisierungsschlüssel aus bootstrap.token
im gewählten privaten Dienstverzeichnis in das Formular einfügen. Diesen Schlüssel
nur an berechtigte Personen weitergeben; er erlaubt das Anlegen neuer Bestände.
Keine Schlüssel als Prozessargumente übergeben. Beenden mit Strg+C.

Für mehrere Rechner HTTPS mit einem gültigen Zertifikat einrichten. HTTP wird nur
an einer wörtlichen Loopback-IP akzeptiert. Zertifikate werden durch die App normal
geprüft. Konfiguration, Rollen, Einladungen, Sicherungsgrenzen und TLS-Einrichtung
stehen in ARCHITEKTUR.md. Den Dienst unter einem eigenen Betriebssystemkonto
betreiben und sein privates Datenverzeichnis sichern. Es wird kein öffentlicher
Teamdienst mitgeliefert oder automatisch gestartet.

Alle Mitglieder können den vollständigen geteilten Tresor einschließlich privater
SSH-Schlüssel entschlüsseln. Lesen verhindert Änderungen. Entzug kann bereits
empfangene Daten nicht zurückrufen. Der Dienst wird für Mitgliedschaft und
Berechtigungen als vertrauenswürdig vorausgesetzt.
README
python3 - "$ROOT" "$OUT" <<'PY'
import json,pathlib,subprocess,sys
root,out=map(pathlib.Path,sys.argv[1:])
(out/'BUILD-INFO.json').write_text(json.dumps(dict(
    codeCommit=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(),
    platform='linux-x64',channel='development-preview',completePlatformAcceptance=False,
    runtimeBundled=True),indent=2)+'\n')
PY
ARCHIVE="$OUTPUT_ROOT/IT-Organizer-Team-Service-preview-linux-x64.tar.gz"
tar -C "$(dirname "$OUT")" -czf "$ARCHIVE" IT-Organizer-Team-Service
# A previously started service may have data beside its executable. Package only
# this fresh staging directory, and preserve any existing local service data.
mkdir -p "$OUTPUT_ROOT/linux/IT-Organizer-Team-Service"
cp -a "$OUT/." "$OUTPUT_ROOT/linux/IT-Organizer-Team-Service/"
(cd "$OUTPUT_ROOT" && sha256sum "$(basename "$ARCHIVE")" > "$(basename "$ARCHIVE").sha256")
