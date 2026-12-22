"""Export reviewed Linux frontend build inputs and the two source crates from the local cache."""

import argparse
import gzip
import hashlib
import io
import json
import os
import re
import subprocess
import sys
import tarfile
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PREFIX = 'IT-Organizer-Frontend-sources'
# Review new modules before including them. Never archive target/, developer config or the checkout.
MODULES = """
branding branding/console branding/ping branding/ping/salmon bridge collection_ui commands comparison_ui design design/icons dialog_ui directory_actions
documentation_ui fonts forms gateway_mfa home_ui import_ui inventory_ui
kico_recovery kico_runtime kico_start kico_upgrade
lock_ui main maintenance mcp navigation
preferences preview_ui rdp rdp_diagnosis rdp_import rdp_record rdp_split rdp_tabs remote_tabs search server_list session_manager settings_ui
system_appearance tab_organization team_ui terminal ui_command_test ui_comparison_test ui_large_rpc_test ui_live_test
ui_lock_test ui_team_live ui_team_test ui_test ui_theme_test vault_tools vault_ui vnc_pointer
vnc_pointer_tests wire workspace_ui
""".split()
INPUTS = """
LICENSE scripts/check-artwork.py scripts/artwork-evidence.json
native/linux-version.txt
native/scripts/windows-resources.rs native/rdp/RdGatewayMfa.ps1 native/scripts/collect-licenses.py native/scripts/license-evidence.json
native/frontend/Cargo.toml native/frontend/Cargo.lock native/migration/Cargo.toml native/migration/Cargo.lock
native/backend/packages.lock.json native/team/client/packages.lock.json native/team/protocol/packages.lock.json
native/team/service/packages.lock.json native/team/tests/packages.lock.json
""".split()
CRATES = {'wayland-protocols-plasma': '0.3.12', 'option-ext': '0.2.0'}

GUIDE = r"""# IT-Organizer Pro · Linux-Frontend

Diese Quellen gehören zum Rust-Frontend für Linux x86-64. Der eigene Code steht unter der MIT-Lizenz
in LICENSE. Die Schriften und Grafiken behalten die in scripts/artwork-evidence.json und unter assets/
genannten Lizenzen. Die zusätzlichen Lockdateien dienen der Lizenzprüfung beim Kompilieren.
Das separat ausgelieferte Backend und weitere Programme sind zum Bauen des Frontends nicht nötig.

## Enthaltene Originalquellen

- crates/wayland-protocols-plasma-0.3.12.crate enthält MIT-lizenzierten Rust-Code und KDE-Protokolle
  mit eigenen Lizenzen. Winit verwendet die aus plasma-wayland-protocols/src/protocols/blur.xml
  erzeugte KWin-Schnittstelle. Für diese XML-Datei gilt LGPL-2.1-or-later, Copyright 2015 Martin
  Gräßlin und Marco Martin. Der Lizenztext steht im entpackten Crate unter plasma-wayland-protocols/COPYING.LIB.
- crates/option-ext-0.2.0.crate enthält den Quellcode unter MPL-2.0 mit LICENSE.txt.

Beide Archive entsprechen unverändert den SHA-256-Werten in native/frontend/Cargo.lock.
Die weiteren Rust-Abhängigkeiten bezieht Cargo gemäß dieser Lockdatei aus dem lokalen Cache
oder von crates.io. Die vollständigen Lizenzhinweise der ausgelieferten Programme stehen
im Binärpaket unter licenses/THIRD-PARTY-NOTICES.txt.

## Neubau

Im entpackten Verzeichnis mit Bash, Rust und Cargo (getesteter Stand 1.98.1), Python ab 3.11,
C-Compiler, pkg-config und den Linux-Entwicklungsbibliotheken für X11, Wayland und OpenGL arbeiten.
Vor dem Ändern der Quellen deren Prüfsummen kontrollieren.

~~~bash
sha256sum --check SHA256SUMS
cargo build --locked --release --manifest-path native/frontend/Cargo.toml
~~~

## Mit einer eigenen Version der Protokolldatei neu bauen

In einer frischen Kopie die beiden Originalarchive entpacken. Die gewünschten Quellen darin
bearbeiten, etwa plasma/wayland-protocols-plasma-0.3.12/plasma-wayland-protocols/src/protocols/blur.xml.
Die Schnittstellen kompatibel halten. Bei Weitergabe von Änderungen Lizenzbedingungen beachten,
geänderte Dateien und Änderungsdatum kenntlich machen.

~~~bash
mkdir plasma
tar -xzf crates/wayland-protocols-plasma-0.3.12.crate -C plasma
tar -xzf crates/option-ext-0.2.0.crate -C plasma
~~~

Nach der Änderung mit einem frischen Zielordner neu kompilieren. Cargo nutzt die lokalen Pfade
für beide Crates. Das funktioniert, solange deren Abhängigkeiten gleich bleiben.
Änderungen für den eigenen Gebrauch und Reverse Engineering zur Fehlersuche an solchen
Änderungen sind zulässig.

~~~bash
export CARGO_TARGET_DIR="$(mktemp -d)"
paths='paths=["plasma/wayland-protocols-plasma-0.3.12","plasma/option-ext-0.2.0"]'
cargo tree --locked --config "$paths" --manifest-path native/frontend/Cargo.toml -i wayland-protocols-plasma
cargo tree --locked --config "$paths" --manifest-path native/frontend/Cargo.toml -i option-ext
cargo build --locked --release --config "$paths" --manifest-path native/frontend/Cargo.toml
~~~

Das Ergebnis liegt unter $CARGO_TARGET_DIR/release/it-organizer-native.
Zum Ausprobieren in einer separaten Kopie des entpackten Linux-Pakets die Datei IT-Organizer-Pro
durch die neu gebaute ausführbare Datei ersetzen. Die übrigen Programme daneben belassen.
"""


def regular(path):
    if path.is_symlink() or path.resolve(strict=True) != path.absolute() or not path.is_file():
        raise ValueError(f'Expected a regular file without symlinks: {path}')
    return path.read_bytes()


def source_files(root):
    files = {name: regular(root / name) for name in INPUTS}
    src = root / 'native/frontend/src'
    expected = {name + '.rs' for name in MODULES}
    actual = {p.relative_to(src).as_posix() for p in src.rglob('*.rs')}
    if actual != expected:
        raise ValueError(f'Review changed Rust source list: {sorted(actual ^ expected)}')
    for name in sorted(expected):
        files['native/frontend/src/' + name] = regular(src / name)
    # Include exactly the shared asset manifest. Its checksums are verified in the staged tree.
    for group in json.loads(files['scripts/artwork-evidence.json'])['groups']:
        if group['scope'] != 'shared':
            continue
        for name in group['sha256']:
            if name == 'LICENSE':
                continue
            if not re.fullmatch(r'assets/(?:[A-Za-z0-9_-]+/)*[A-Za-z0-9_-][A-Za-z0-9._-]*', name):
                raise ValueError(f'Invalid asset path: {name!r}')
            files[name] = regular(root / name)
    return files


def add_crates(files, cargo_home):
    lock = tomllib.loads(files['native/frontend/Cargo.lock'].decode())
    for name, version in CRATES.items():
        matches = [p for p in lock['package'] if p['name'] == name]
        if len(matches) != 1 or matches[0]['version'] != version:
            raise ValueError(f'Review changed source crate: {name}')
        filename = f'{name}-{version}.crate'
        candidates = list((cargo_home / 'registry/cache').glob('index.crates.io-*/' + filename))
        if len(candidates) != 1:
            raise ValueError(f'Missing or ambiguous Cargo archive: {filename}')
        data = regular(candidates[0])
        if hashlib.sha256(data).hexdigest() != matches[0]['checksum']:
            raise ValueError(f'Cargo checksum mismatch: {filename}')
        files['crates/' + filename] = data


def write_archive(output, files):
    files = {**files, 'README.md': GUIDE.encode()}
    files['SHA256SUMS'] = ''.join(
        f'{hashlib.sha256(data).hexdigest()}  {name}\n' for name, data in sorted(files.items())
    ).encode()
    with (
        output.open('xb') as raw,
        gzip.GzipFile(filename='', mode='wb', fileobj=raw, mtime=0, compresslevel=9) as zipped,
    ):
        with tarfile.open(fileobj=zipped, mode='w', format=tarfile.USTAR_FORMAT) as archive:
            for name, data in sorted(files.items()):
                entry = tarfile.TarInfo(f'{PREFIX}/{name}')
                entry.size = len(data)
                archive.addfile(entry, io.BytesIO(data))


def export(output, root, cargo_home):
    files = source_files(root)
    with tempfile.TemporaryDirectory() as temp:
        stage = Path(temp).resolve()
        for name, data in files.items():
            dest = stage / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)
        subprocess.run(
            [sys.executable, '-I', '-B', str(stage / 'native/scripts/collect-licenses.py'), '--check-locks'], check=True
        )
    add_crates(files, cargo_home)
    write_archive(output, files)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    try:
        export(args.output, ROOT, Path(os.getenv('CARGO_HOME', Path.home() / '.cargo')).absolute())
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as error:
        parser.error(str(error))
