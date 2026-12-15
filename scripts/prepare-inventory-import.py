"""Prepare catalog_preview_import arguments from a server-bestandsaufnahme JSON.

Reads public SSH material only. Does not connect to or modify an Organizer vault.
A package is capped at the MCP tool's 60 KB input limit.
"""

import argparse
import json
import uuid
from pathlib import Path


def stable_id(label):
    return uuid.uuid5(uuid.NAMESPACE_URL, 'it-organizer-inventory:' + label).hex


def prepare(source, public_key):
    data = json.loads(source.read_text())
    if data.get('format') != 'server-bestandsaufnahme' or data.get('version') != 1:
        raise ValueError('Unbekanntes Bestandsformat')
    public = public_key.read_text().strip()
    if not public.startswith(('ssh-', 'ecdsa-')) or len(public.splitlines()) != 1:
        raise ValueError('Eine einzelne öffentliche SSH-Schlüsseldatei (.pub) angeben')
    # Match by public fingerprint, never by private-key filename alone.
    import subprocess

    fp = subprocess.run(
        ['ssh-keygen', '-lf', str(public_key)], check=True, capture_output=True, text=True
    ).stdout.split()[1]
    key_id = stable_id('ssh:' + fp)
    servers = []
    for product in data['produkte']:
        access = product.get('zugang', {})
        inv = product.get('inventar', {})
        identity = product['anbieter'] + ':' + str(product.get('anbieter_id') or product.get('ipv4') or product['name'])
        ident = stable_id(identity)
        host = product.get('ipv4') or product.get('hostname')
        if not host:
            raise ValueError('Zieladresse fehlt: ' + product['name'])
        note = json.dumps(product, ensure_ascii=False, indent=2)
        server = dict(
            id=ident,
            name=product['name'],
            host=host,
            project=product['anbieter']
            + (' / ' + product['anbieter_projekt'] if product.get('anbieter_projekt') else ''),
            user=access.get('benutzer') or '',
            protocol='SSH',
            notes=[
                dict(
                    id=stable_id(identity + ':inventory'),
                    title='Bestandsaufnahme ' + data['stand'],
                    text=note,
                    source='Anbieterübersicht, Benutzerangaben und SSH-Grundinventar; Prüfstatus je Feld',
                )
            ],
        )
        if access.get('port') is not None:
            server['port'] = access['port']
        else:
            server['notes'].append(
                dict(
                    id=stable_id(identity + ':port'),
                    title='Zugangsport noch ungeprüft',
                    text='Der Organizer benötigt einen Port. Der Standardwert 22 ist kein geprüfter Zugang. Tatsächliches Protokoll, Port und Schlüssel müssen noch ermittelt werden.',
                    source='Offene Zuordnung',
                )
            )
        if inv.get('betriebssystem'):
            server['os'] = inv['betriebssystem']
        if inv.get('dienste'):
            server['services'] = inv['dienste']
        if access.get('schluessel_fingerprint') == fp:
            server['keyId'] = key_id
        raw = product.get('inventar_rohprotokoll') or inv.get('rohprotokoll')
        if raw:
            path = (source.parent / raw).resolve()
            # Only local inventory text inside the source directory, never private-key paths.
            if not path.is_relative_to(source.parent.resolve()) or path.suffix != '.txt':
                raise ValueError('Ungültiger Protokollpfad')
            server['notes'].append(
                dict(
                    id=stable_id(identity + ':raw'),
                    title='SSH-Erfassungsprotokoll',
                    text=path.read_text(),
                    source='Lesende SSH-Abfrage; Momentaufnahme',
                )
            )
        servers.append(server)
    return dict(servers=servers, keys=[dict(id=key_id, name=public_key.stem, publicKey=public)])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', type=Path)
    parser.add_argument('--public-key', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    batch = prepare(args.source.resolve(), args.public_key)
    # Split by server to retain every observation without exceeding the wire limit.
    packets = []
    packet = dict(servers=[], keys=batch['keys'])
    for server in batch['servers']:
        trial = dict(servers=packet['servers'] + [server], keys=batch['keys'])
        if len(json.dumps(trial, ensure_ascii=False).encode()) > 60000:
            if not packet['servers']:
                raise ValueError('Ein Server überschreitet das MCP-Limit')
            packets.append(packet)
            packet = dict(servers=[server], keys=batch['keys'])
        else:
            packet = trial
        if len(json.dumps(packet, ensure_ascii=False).encode()) > 60000:
            raise ValueError('Ein Server überschreitet das MCP-Limit')
    if packet['servers']:
        packets.append(packet)
    args.output.mkdir(parents=True, exist_ok=True)
    for index, packet in enumerate(packets, 1):
        path = args.output / f'catalog-import-{index:02}.json'
        path.write_text(json.dumps(dict(batch=packet), ensure_ascii=False, indent=2) + '\n')
        print(f'{path}: {len(packet["servers"])} Einträge, nur öffentlicher Schlüssel')


if __name__ == '__main__':
    main()
