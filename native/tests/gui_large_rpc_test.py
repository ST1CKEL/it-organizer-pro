"""Real frontend bridge and server form with a view larger than the old 40 MB cap."""

import argparse
import json
import os
import subprocess
import tempfile
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument('--frontend', type=Path, required=True)
parser.add_argument('--backend', type=Path, required=True)
parser.add_argument('--fixture-builder', type=Path, required=True)
parser.add_argument('--output', type=Path, required=True)
args = parser.parse_args()
output = args.output.resolve()
output.mkdir(parents=True, exist_ok=True)
(output / 'result.json').unlink(missing_ok=True)
dotnet = Path(os.environ.get('DOTNET_ROOT', Path.home() / '.local/share/it-organizer-dev/dotnet')) / (
    'dotnet.exe' if os.name == 'nt' else 'dotnet'
)
with tempfile.TemporaryDirectory(prefix='itop-ui-large-rpc-') as directory:
    fixture = subprocess.run(
        [str(dotnet), str(args.fixture_builder.resolve()), '--large-rpc-fixture', directory],
        capture_output=True,
        text=True,
        encoding='utf-8',
        check=True,
        timeout=60,
    )
    seed = json.loads(fixture.stdout)
    assert seed['snapshotBytes'] > 40_000_000 and seed['plaintextBytes'] <= 40_000_000
    (output / 'fixture.json').write_text(json.dumps(seed, indent=2) + '\n')
    env = {k: v for k, v in os.environ.items() if not k.startswith('ITOP_UI_')}
    env.update(
        ITOP_DATA_DIR=directory,
        ITOP_BACKEND=str(args.backend.resolve()),
        ITOP_UI_LARGE_RPC_REPORT=str(output / 'result.json'),
        ITOP_UI_VIEW='large-rpc-live',
        ITOP_UI_SHOT=str(output / 'unused.png'),
        ITOP_UI_THEME='light',
    )
    with (output / 'frontend.log').open('w') as log:
        result = subprocess.run(
            [str(args.frontend.resolve())], env=env, stdout=log, stderr=subprocess.STDOUT, timeout=160
        )
    assert result.returncode == 0, 'Inspect frontend.log'
    report = json.loads((output / 'result.json').read_text())
    assert report and all(report.values()), report
    print(
        'PASS actual large view: keyboard server edit, bridge save, complete documentation, lock and encrypted reopen'
    )

with tempfile.TemporaryDirectory(prefix='itop-ui-rpc-fault-') as directory:
    env = {k: v for k, v in os.environ.items() if not k.startswith('ITOP_UI_')}
    fake_backend = args.fixture_builder.resolve().with_suffix('.exe' if os.name == 'nt' else '')
    env.update(
        ITOP_DATA_DIR=directory,
        ITOP_BACKEND=str(fake_backend),
        ITOP_TEST_PROTOCOL_FAILURE='1',
        ITOP_UI_LARGE_RPC_REPORT=str(output / 'fault-result.json'),
        ITOP_UI_VIEW='rpc-fault-live',
        ITOP_UI_SHOT=str(output / 'unused-fault.png'),
        ITOP_UI_THEME='dark',
    )
    with (output / 'fault-frontend.log').open('w') as log:
        result = subprocess.run(
            [str(args.frontend.resolve())], env=env, stdout=log, stderr=subprocess.STDOUT, timeout=40
        )
    assert result.returncode == 0, 'Inspect fault-frontend.log'
    report = json.loads((output / 'fault-result.json').read_text())
    assert report and all(report.values()), report
    print('PASS malformed backend reply: actual frontend lock, secret/clipboard cleanup and backend stdin closure')
