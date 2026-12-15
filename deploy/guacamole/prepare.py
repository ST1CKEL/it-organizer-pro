"""Prepare a fresh Guacamole deployment without printing credentials."""

import argparse
import hashlib
import os
import secrets
import subprocess
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('engine', choices=['docker', 'podman'])
args = parser.parse_args()
directory = Path(os.environ.get('ITOP_GUAC_DIR', ''))
parents = directory.resolve().parents
if (
    not directory.is_absolute()
    or Path(__file__).resolve().parent in parents
    or any((p / '.git').exists() for p in parents)
):
    parser.error('ITOP_GUAC_DIR muss einen absoluten Pfad außerhalb des Projekts enthalten.')
if directory.exists():
    parser.error('Das Konfigurationsverzeichnis existiert bereits. Bei Neustarts nur Compose verwenden.')

schema = subprocess.check_output(
    [
        args.engine,
        'run',
        '--rm',
        '--network=none',
        'docker.io/guacamole/guacamole:1.6.0',
        '/opt/guacamole/bin/initdb.sh',
        '--postgresql',
    ],
    text=True,
)

# The schema creates an administrator with a known password. Replace both
# credentials within the same transaction, before the first network login.
admin = 'admin-' + secrets.token_hex(6)
password = secrets.token_urlsafe(32)
salt = secrets.token_hex(32).upper()
digest = hashlib.sha256((password + salt).encode()).hexdigest()
sql = f"""BEGIN;
{schema}
DO $$
BEGIN
    UPDATE guacamole_user SET password_salt = decode('{salt}', 'hex'),
        password_hash = decode('{digest}', 'hex')
    WHERE entity_id = (SELECT entity_id FROM guacamole_entity WHERE name = 'guacadmin' AND type = 'USER');
    IF NOT FOUND THEN RAISE EXCEPTION 'Missing initial administrator'; END IF;
    UPDATE guacamole_entity SET name = '{admin}' WHERE name = 'guacadmin' AND type = 'USER';

    EXECUTE format('CREATE ROLE guacamole LOGIN PASSWORD %L',
        rtrim(split_part(pg_read_file('/run/secrets/guacamole.properties'), ': ', 2), chr(10)));
END $$;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO guacamole;
GRANT SELECT, USAGE ON ALL SEQUENCES IN SCHEMA public TO guacamole;
COMMIT;
"""

os.umask(0o077)
directory.mkdir(parents=True, mode=0o700)
(directory / 'admin.txt').write_text(f'Benutzer: {admin}\nPasswort: {password}\n')
# The private parent stays 0700. Mount individual files read-only so the
# separate non-root container users can read them despite UID mapping.
for name, data in {
    'init.sql': sql,
    'postgres': secrets.token_hex(32),
    'guacamole.properties': f'postgresql-password: {secrets.token_hex(32)}\n',
}.items():
    path = directory / name
    path.write_text(data)
    path.chmod(0o444)
print(f'Erstzugang in {directory / "admin.txt"}')
