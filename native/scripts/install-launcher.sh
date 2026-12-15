#!/usr/bin/env bash
set -euo pipefail
python3 - "$(dirname -- "${BASH_SOURCE[0]}")" "$@" <<'PY'
import argparse
import os
from pathlib import Path
import tempfile

parser = argparse.ArgumentParser(description='Linux-Menüeintrag für IT-Organizer anlegen')
parser.add_argument('package', type=Path)
parser.add_argument('--executable', type=Path)
parser.add_argument('--classic-icon', type=Path)
parser.add_argument('--output', type=Path, help='Desktop-Datei im Paket erzeugen')
args = parser.parse_args()
binary = (args.executable or args.package / 'IT-Organizer-Pro').resolve()
if not binary.is_file() or not os.access(binary, os.X_OK):
    parser.error(f'Das ausführbare Programm fehlt: {binary}')

# Desktop files unescape string values before parsing Exec arguments and field codes.
def desktop_string(value):
    return str(value).replace('\\', '\\\\').replace('\n', '\\n').replace('\r', '\\r').replace('\t', '\\t')

def exec_argument(value):
    quoted = ''.join('\\' + ch if ch in '\\"$`' else ch for ch in str(value))
    return '"' + desktop_string(quoted.replace('%', '%%')) + '"'

def write_entry(path, content):
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = tempfile.NamedTemporaryFile(mode='w', encoding='utf-8', dir=path.parent, delete=False)
    staged = Path(tmp.name)
    try:
        with tmp:
            tmp.write(content)
        staged.chmod(0o755)
        staged.replace(path)
    finally:
        staged.unlink(missing_ok=True)

classic = args.classic_icon is not None
app_id = 'de.it-organizer.classic' if classic else 'de.stickelbroeck.itorganizer.native'
name = 'IT-Organizer Classic' if classic else 'IT-Organizer Pro'
icon = args.classic_icon.resolve() if classic else binary.with_name('icon.png')
# GIO validates the first token before it expands %% in program paths.
command = 'sh -c ' + exec_argument('exec "$1"') + ' it-organizer ' + exec_argument(binary)
entry = (f'[Desktop Entry]\nVersion=1.0\nType=Application\nName={name}\n'
         f'Exec={command}\nIcon={desktop_string(icon)}\n'
         'Comment=Server, Zugänge und Dokumentation\nTerminal=false\nCategories=Utility;\n')
if not classic:
    entry += f'StartupWMClass={app_id}\n'
if args.output:
    write_entry(args.output, entry)
else:
    folder = Path(os.environ.get('XDG_DATA_HOME') or Path.home() / '.local/share') / 'applications'
    write_entry(folder / (app_id + '.desktop'), entry)
    # Keep existing favorites using the former default desktop ID working.
    old_default = folder / 'de.it-organizer.pro.desktop'
    if not classic and old_default.is_file():
        write_entry(old_default, entry + 'NoDisplay=true\n')
    print(f'{name} ist im persönlichen Anwendungsmenü eingetragen.')
PY
