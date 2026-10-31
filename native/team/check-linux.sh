#!/usr/bin/env bash
set -euo pipefail
team_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
repo_dir="$(cd -- "$team_dir/../.." && pwd)"
itop_dotnet="${ITOP_DOTNET:-dotnet}"
if [[ "$(uname -s)" != Linux ]]; then
  echo 'Diese Integrationsprüfung verwendet die Linux-Zertifikatsspeicher und /proc.' >&2
  exit 1
fi
cargo test --locked --manifest-path "$repo_dir/native/migration/Cargo.toml"
cargo build --locked --release --manifest-path "$repo_dir/native/migration/Cargo.toml" --bin itop-team-crypto
"$itop_dotnet" restore "$team_dir/tests/Organizer.Team.Tests.csproj" --locked-mode
"$itop_dotnet" run --no-restore --configuration Release --project "$team_dir/tests/Organizer.Team.Tests.csproj" -- \
  "$repo_dir/native/migration/target/release/itop-team-crypto"
