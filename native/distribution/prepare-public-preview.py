"""Prepare an immutable public preview, preserving all previously checked binaries."""
import hashlib
import json
import pathlib
import shutil
import tarfile

root = pathlib.Path(__file__).resolve().parents[2]
record = json.loads(pathlib.Path(__file__).with_name('website-release.json').read_text())
base = root / 'native/output/fluent-preview'
source = json.loads((base / 'preview.json').read_text())
assert source['codeCommit'] == record['productCodeCommit'] and source['checks']['productionFrontendStart']
archive_name = source['package']
report_name = next(link['url'].rsplit('/',1)[1] for link in record['project']['downloads'] if link['type']=='validation')
sums_name = next(link['url'].rsplit('/',1)[1] for link in record['project']['downloads'] if link['type']=='sha256')
source_archive = base / archive_name
assert hashlib.sha256(source_archive.read_bytes()).hexdigest() == source['sha256']
output = root / 'native/output/website-release' / record['releaseId'] / 'linux'
if (output / 'release.json').exists():
    manifest = json.loads((output / 'release.json').read_text())
    assert manifest['sourceArchiveSha256'] == source['sha256']
    assert hashlib.sha256((output / archive_name).read_bytes()).hexdigest() == manifest['sha256']
    assert (output/report_name).is_file() and (output/sums_name).is_file()
    print('Existing immutable publication candidate verified:', output)
    raise SystemExit(0)
output.mkdir(parents=True, exist_ok=True)
expanded = output / 'expanded'
with tarfile.open(source_archive) as tar:
    tar.extractall(expanded, filter='data')
app = expanded / 'IT-Organizer-Pro'
info = json.loads((app / 'BUILD-INFO.json').read_text())
info.update(publiclyPublished=True, distributionChannel='public-preview', releaseId=record['releaseId'], full2026GoalComplete=False)
(app / 'BUILD-INFO.json').write_text(json.dumps(info, indent=2) + '\n')
notice = '''# Öffentliche Fluent-Entwicklungsvorschau / Public Fluent development preview

31. Oktober 2026 · Linux x64 · Produktcode afb3f8c

Dies ist eine öffentliche Entwicklungsvorschau der nativen App. Enthalten sind die Fluent-orientierte Gestaltung, persönliche Anzeigeeinstellungen, Befehlsübersicht, SSH-Terminal, VNC-Verbindungen und der verschlüsselte Tresor. Gemeinsame Bestände sind noch nicht enthalten. Der vollständige Ausbau und die erneute Plattformabnahme laufen weiter. Windows/macOS sind für diesen Fluent-Stand noch nicht freigegeben.

Archiv entpacken und IT-Organizer-Pro starten. Für einen Menüeintrag optional install-launcher.sh ausführen. X11 oder Wayland, OpenGL 2.0 oder neuer und ein Desktop-Portal für Dateidialoge werden benötigt. Die .NET-Laufzeit ist enthalten. Vor einem Versionswechsel eine verschlüsselte Komplettsicherung erstellen und die bisherige App schließen. Die App startet ohne Beispieldaten; die Website-Bilder zeigen künstliche Testdaten. Nutzdaten bleiben auf deinem Gerät.

This is a public development preview of the native Linux app. Shared workspaces are not included yet. Further development and platform acceptance remain in progress. Extract the archive and launch IT-Organizer-Pro. The .NET runtime is bundled. Requires X11 or Wayland, OpenGL 2.0 or newer and a desktop portal for file dialogs. Create an encrypted complete backup and close the previous app before switching versions. Website images use synthetic test data; the app starts without sample data. Your workspace data stays on your device.

Download: https://stickelbroeck.com/#it-organizer-pro
'''
(app / 'PUBLIC-PREVIEW.md').write_text(notice)
readme = app / 'LIESMICH.md'
readme.write_text('Öffentliche Entwicklungsvorschau: siehe PUBLIC-PREVIEW.md für Veröffentlichungsstand und Installation.\n\n' + readme.read_text())
validation = f'''IT-Organizer Pro – öffentliche Fluent-Entwicklungsvorschau
31. Oktober 2026 · Linux x64
Produktcode: {source['codeCommit']}

Erfolgreich lokal geprüft: 19 Rust-Frontendprüfungen; 18 native Darstellungen in Hell/Dunkel, kleinen Fenstern und kompakter Dichte; Befehlsnavigation sowie Einrichten und Entsperren über die nativen Passphrasenfelder mit egui-Ereignissen. Die Prüfung deckt das Gesamtprodukt nicht vollständig ab und ersetzt keine vollständige reale Tastatur-/Bedienhilfenabnahme.

Echte Bash-, vim- und htop-Prozesse; VNC direkt, über denselben SSH-Server und über einen separaten Gateway; Eingaben, Größenänderung, parallele Sitzungen, Rücksprung ohne Neuverbindung, Trennen, Sperren, reguläres Shell-Ende und vollständiger Verbindungsabbau erfolgreich. Eine verschlüsselte Komplettsicherung wurde wiederhergestellt. Das eigenständige Paket besteht den Backend-Laufzeittest. Das tatsächliche Produktionsfrontend startet im getrennten Linux-Grafikdesktop mit dem mitgelieferten Backend. Kein opt-in UI-Testtreiber im Download.

Geprüfte Plattform dieses Fluent-Pakets: Fedora Linux 44 / x64. Windows/macOS wurden für den neuen Gestaltungsstand noch nicht freigegeben. Gemeinsame Bestände, weitere Verwaltungsabläufe, tatsächlicher Systemfarbschemawechsel und die vollständige manuelle Plattformabnahme sind noch offen. Es handelt sich um eine öffentliche Entwicklungsvorschau, keinen Abschluss des 2026-Gesamtziels.

Tested locally: 19 Rust frontend checks, 18 native views, command and passphrase entry with egui events, real Bash/vim/htop and three VNC transports, session teardown, encrypted backup restoration, bundled backend checks and production frontend startup. Shared workspaces and full platform/manual acceptance remain incomplete. Windows/macOS are not released for this Fluent build.

Produktrevision: {source['codeCommit']}
Dieser öffentliche Bericht enthält die maßgeblichen Prüfergebnisse der angebotenen Linux-Vorschau.
'''
(output / report_name).write_text(validation)
(app / 'VALIDATION.md').write_text(validation)
with tarfile.open(output / archive_name, 'w:gz') as tar:
    tar.add(app, arcname='IT-Organizer-Pro')
with tarfile.open(output / archive_name) as tar:
    assert len(tar.getnames()) == len(set(tar.getnames()))
    for name, digest in source['binarySha256'].items():
        assert hashlib.sha256(tar.extractfile('IT-Organizer-Pro/' + name).read()).hexdigest() == digest
    assert all(not any(part in name for part in ['SSH_KEY', 'updater.key', 'workspace.itvault', '.itbackup']) for name in tar.getnames())
digest = hashlib.sha256((output / archive_name).read_bytes()).hexdigest()
size = (output / archive_name).stat().st_size
(output / sums_name).write_text(''.join(hashlib.sha256((output / name).read_bytes()).hexdigest() + '  ' + name + '\n' for name in [archive_name, report_name]))
(output / 'release.json').write_text(json.dumps(dict(format='it-organizer-public-preview-v1', releaseId=record['releaseId'], channel='preview', full2026GoalComplete=False, codeCommit=source['codeCommit'], sourceArchiveSha256=source['sha256'], platform='linux-x64', file=archive_name, sha256=digest, size=size, binaries=source['binarySha256']), indent=2) + '\n')
shutil.rmtree(expanded)
print('Prepared public preview without changing the four verified binaries:', output)
print('SHA-256:', digest)
