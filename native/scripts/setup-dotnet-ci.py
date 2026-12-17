"""Install just the reviewed .NET SDK on a GitHub runner, including its own license files."""

import hashlib
import json
import os
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def verify_archive(path, checksum):
    with path.open('rb') as stream:
        if hashlib.file_digest(stream, 'sha512').hexdigest() != checksum:
            raise ValueError(f'{path.name}: SDK archive differs from the reviewed Microsoft release')


def install(rid):
    version = json.loads((ROOT / 'global.json').read_text(encoding='utf-8'))['sdk']['version']
    evidence = json.loads((ROOT / 'native/scripts/license-evidence.json').read_text(encoding='utf-8'))
    checksum = evidence['dotnet_sdk'][version][rid]
    suffix = 'zip' if rid == 'win-x64' else 'tar.gz'
    name = f'dotnet-sdk-{version}-{rid}.{suffix}'
    url = f'https://builds.dotnet.microsoft.com/dotnet/Sdk/{version}/{name}'
    temp = Path(os.environ['RUNNER_TEMP'])
    dest = temp / 'itop-dotnet'
    dest.mkdir()
    with tempfile.TemporaryDirectory(dir=temp) as folder:
        staging = Path(folder)
        archive = staging / name
        subprocess.run(
            ['curl', '--fail', '--silent', '--show-error', '--retry', '3', '--output', archive, url],
            check=True,
        )
        verify_archive(archive, checksum)
        if suffix == 'zip':
            with zipfile.ZipFile(archive) as package:
                package.extractall(dest)
        else:
            subprocess.run(['tar', '-xzf', archive, '-C', dest], check=True)

        if rid == 'win-x64':
            # Exercise the framework-dependent EXE with the same minimum runtime
            # as the release, without including that runtime in the product ZIP.
            runtime = staging / 'dotnet-runtime-10.0.16-win-x64.zip'
            runtime_url = 'https://builds.dotnet.microsoft.com/dotnet/Runtime/10.0.16/' + runtime.name
            subprocess.run(
                ['curl', '--fail', '--silent', '--show-error', '--retry', '3', '--output', runtime, runtime_url],
                check=True,
            )
            verify_archive(runtime, evidence['windows_test_runtime'][runtime.name])
            with zipfile.ZipFile(runtime) as package:
                for name in package.namelist():
                    if name.startswith(('host/fxr/10.0.16/', 'shared/Microsoft.NETCore.App/10.0.16/')):
                        package.extract(name, dest)

    cli = dest / ('dotnet.exe' if rid == 'win-x64' else 'dotnet')
    actual = subprocess.check_output([cli, '--version'], cwd=ROOT, encoding='utf-8').strip()
    if actual != version:
        raise ValueError(f'Expected .NET SDK {version}, got {actual}')
    with Path(os.environ['GITHUB_PATH']).open('a', encoding='utf-8') as file:
        print(dest, file=file)
    with Path(os.environ['GITHUB_ENV']).open('a', encoding='utf-8') as file:
        print(f'DOTNET_ROOT={dest}', file=file)
        if rid == 'win-x64':
            print(f'DOTNET_ROOT_X64={dest}', file=file)
    print(f'Verified .NET SDK {version} for {rid}')


if __name__ == '__main__':
    install(sys.argv[1])
