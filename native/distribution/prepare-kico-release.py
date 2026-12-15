"""Prepare a native KICO stable release locally, using detached publisher signatures."""

import argparse
import base64
import hashlib
import json
import plistlib
import re
import tarfile
import tempfile
import zipfile
from datetime import datetime, timezone
from pathlib import Path

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

APP = "it-organizer-pro"
ORIGIN = "https://download.kico-dev.de"
ROOT = Path(__file__).resolve().parents[2]
PLATFORMS = {
    ("linux", "x86_64"): "linux-x64",
    ("windows", "x86_64"): "windows-x64",
    ("macos", "x86_64"): "macos-x64",
    ("macos", "aarch64"): "macos-arm64",
}


def decode(value):
    return base64.b64decode(value, validate=True)


def verify_signature(path, digest, comment, public_key):
    with path.open("rb") as stream:
        contents = stream.read(16001)
    if len(contents) > 16000:
        raise ValueError("Signaturdatei zu groß")
    contents = contents.strip()
    if not contents.startswith(b"untrusted comment: "):
        contents = decode(contents)
    lines = contents.splitlines()
    if len(lines) != 4 or not lines[0].startswith(b"untrusted comment: ") or lines[2] != b"trusted comment: " + comment:
        raise ValueError("Signierte Paketidentität passt nicht zu Produkt, Version oder Plattform")
    signature = decode(lines[1])
    if (
        len(public_key) != 42
        or public_key[:2] != b"Ed"
        or len(signature) != 74
        or signature[:10] != b"ED" + public_key[2:10]
    ):
        raise ValueError("Signaturalgorithmus oder Herausgeberschlüssel passt nicht")
    key = Ed25519PublicKey.from_public_bytes(public_key[10:])
    key.verify(signature[10:], digest)
    key.verify(decode(lines[3]), signature[10:] + comment)
    return base64.b64encode(b"\n".join(lines) + b"\n").decode("ascii")


def check_build(path, extension, version, platform):
    minimum_os_version = None
    if extension == "tar.gz":
        with tarfile.open(path, "r:gz") as archive:
            member = archive.getmember("IT-Organizer-Pro/BUILD-INFO.json")
            if not member.isfile() or member.size > 65536:
                raise ValueError("Ungültige BUILD-INFO.json")
            record = json.loads(archive.extractfile(member).read())
    else:
        with zipfile.ZipFile(path) as archive:
            member = archive.getinfo(f"{platform}/build-status.json")
            if member.file_size > 65536:
                raise ValueError("Ungültige build-status.json")
            record = json.loads(archive.read(member))
            if platform.startswith("macos-"):
                info_file = archive.getinfo(f"{platform}/IT-Organizer Pro.app/Contents/Info.plist")
                if info_file.file_size > 65536:
                    raise ValueError("Ungültige Info.plist")
                info = plistlib.loads(archive.read(info_file))
                if not isinstance(info, dict):
                    raise ValueError("Ungültige Info.plist")
                minimum_os_version = info.get("LSMinimumSystemVersion")
                if not isinstance(minimum_os_version, str) or not re.fullmatch(
                    r"[0-9]+(?:\.[0-9]+){1,2}", minimum_os_version
                ):
                    raise ValueError("Die macOS-Mindestversion fehlt oder ist ungültig")
    if record.get("version") != version or record.get("platform") != platform:
        raise ValueError("Version oder Plattform im gebauten Archiv stimmt nicht überein")
    return minimum_os_version


def prepare(output, version, notes, inputs):
    if not re.fullmatch(r"(?:0|[1-9][0-9]{0,9})(?:\.(?:0|[1-9][0-9]{0,9})){2}", version) or any(
        int(part) > 2**31 - 1 for part in version.split(".")
    ):
        raise ValueError("Erwartet wird eine stabile Version aus drei Zahlen")
    key_config = json.loads((ROOT / "classic/src-tauri/tauri.conf.json").read_text())
    public_key = decode(decode(key_config["plugins"]["updater"]["pubkey"]).splitlines()[1])
    base = output / APP
    base.mkdir(parents=True, exist_ok=True)
    destination = base / version
    if destination.exists():
        raise FileExistsError(f"Release-Ordner existiert bereits: {destination}")
    artifacts = []
    seen = set()
    with tempfile.TemporaryDirectory(dir=base, prefix=".prepare-") as directory:
        stage = Path(directory) / "release"
        stage.mkdir()
        for os_name, arch, source, sig in inputs:
            target = (os_name, arch)
            if target not in PLATFORMS or target in seen:
                raise ValueError(f"Unbekannte oder doppelte Plattform: {target}")
            seen.add(target)
            source = Path(source)
            if source.name.endswith(".zip"):
                extension = "zip"
            elif os_name == "linux" and source.name.endswith(".tar.gz"):
                extension = "tar.gz"
            else:
                raise ValueError(f"Ungeeignetes natives Archiv: {source}")
            filename = f"IT-Organizer-Pro-{version}-{os_name}-{arch}.{extension}"
            sha = hashlib.sha256()
            digest = hashlib.blake2b()
            size = 0
            with source.open("rb") as src, (stage / filename).open("xb") as dest:
                while chunk := src.read(1024 * 1024):
                    size += len(chunk)
                    if size > 536870912:
                        raise ValueError("Das Archiv überschreitet das Downloadlimit der App")
                    sha.update(chunk)
                    digest.update(chunk)
                    dest.write(chunk)
            comment = f"{APP} {version} {os_name} {arch}".encode("ascii")
            signature = verify_signature(Path(sig), digest.digest(), comment, public_key)
            minimum = check_build(stage / filename, extension, version, PLATFORMS[target])
            artifact = dict(
                os=os_name,
                arch=arch,
                kind="both",
                filename=filename,
                url=f"{ORIGIN}/{APP}/{version}/{filename}",
                size=size,
                sha256=sha.hexdigest(),
                signature=signature,
            )
            if minimum:
                artifact["minimum_os_version"] = minimum
            artifacts.append(artifact)
        released = datetime.now(timezone.utc).isoformat(timespec="seconds").replace("+00:00", "Z")
        latest = dict(
            version=version, channel="stable", published_at=released, notes=notes, mandatory=False, artifacts=artifacts
        )
        (stage / "release.json").write_text(json.dumps(latest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        stage.rename(destination)
    return destination


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True)
    parser.add_argument("--notes", required=True)
    parser.add_argument("--output", type=Path, default=ROOT / "native/output/kico")
    parser.add_argument(
        "--artifact", nargs=4, action="append", required=True, metavar=("OS", "ARCH", "ARCHIV", "SIGNATUR")
    )
    args = parser.parse_args()
    try:
        print(prepare(args.output, args.version, args.notes, args.artifact))
    except InvalidSignature:
        parser.exit(1, "Die Herausgebersignatur ist ungültig.\n")
    except (
        ValueError,
        OSError,
        KeyError,
        tarfile.TarError,
        zipfile.BadZipFile,
        plistlib.InvalidFileException,
    ) as error:
        parser.exit(1, f"{error}\n")
