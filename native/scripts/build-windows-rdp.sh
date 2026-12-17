#!/usr/bin/env bash
# Build the Windows x64 release from the current commit and an audited RDP module.
set -euo pipefail
export LC_ALL=C.UTF-8 TZ=UTC SOURCE_DATE_EPOCH=1797465600 DOTNET_CLI_TELEMETRY_OPTOUT=1
module=$(realpath -e -- "${1:?Pass the RDP staging directory produced by native/rdp/build-windows.sh}")
output=$(realpath -m -- "${2:?Pass a new output directory}")
[[ ! -e "$output" ]] || { echo "Output path already exists" >&2; exit 1; }
cd "$(dirname -- "${BASH_SOURCE[0]}")/../.."
commit=$(git rev-parse --verify HEAD)
tmp=$(mktemp -d)
trap 'rm -r -- "$tmp"' EXIT
mkdir "$tmp"/{src,publish,package}
git archive "$commit" | tar -x -C "$tmp/src"
cd "$tmp/src"
python3 native/rdp/check_distribution.py "$module/itop-rdp.exe"
target=x86_64-pc-windows-gnu
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
export RUSTFLAGS="-C link-arg=-Wl,--no-insert-timestamp -C link-arg=-static-libgcc --remap-path-prefix=$PWD=/src --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=${RUSTUP_HOME:-$HOME/.rustup}=/rustup --remap-path-prefix=$tmp=/build"
for project in frontend migration; do
    features=()
    if [[ $project == frontend ]]; then features=(--features windows-runtime); fi
    cargo build "${features[@]}" --locked --release --target "$target" --manifest-path "native/$project/Cargo.toml"
done
dotnet restore native/backend/Organizer.Backend.csproj --locked-mode
dotnet publish native/backend/Organizer.Backend.csproj -c Release -r win-x64 --self-contained false \
    -p:RuntimeFrameworkVersion=10.0.16 -p:NuGetLockFilePath=obj/publish.lock.json \
    -p:PublishSingleFile=true -p:DebugType=None -p:DebugSymbols=false -o "$tmp/publish"
cp -- "$module"/{itop-rdp.exe,RDP-NOTICES.txt} "$module"/*.dll "$tmp/publish/"
export ITOP_PUBLISH_ASSETS="$PWD/native/backend/obj/project.assets.json"
python3 native/scripts/package-ci.py windows-x64 --stable-candidate --windows-gnu \
    --code-commit "$commit" --publish-dir "$tmp/publish" --output-root "$tmp/package"
mkdir -p -- "$(dirname -- "$output")"
mv -T -- "$tmp/package" "$output"
sha256sum "$output/windows-x64.zip"
