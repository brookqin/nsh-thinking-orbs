#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 2 || "$(uname -s)" != Darwin ]]; then
  echo "Usage (macOS): $0 /absolute/path/to/nsh-0.9/bin/nsh /absolute/path/to/nsh-0.10/bin/nsh" >&2
  exit 2
fi

root=$(cd "$(dirname "$0")/.." && pwd -P)
work=$(mktemp -d "${TMPDIR:-/tmp}/orbs-compat.XXXXXX")
trap 'rm -rf "$work"' EXIT

check_series() (
  local cli=$1 series=$2 reported version app manifest lock cores
  reported=$("$cli" --version)
  version=$(printf '%s\n' "$reported" | awk '{print $2}')
  case "$version" in
    "$series".*) ;;
    *) echo "Expected NSH $series.x; got $reported" >&2; exit 2 ;;
  esac

  app="$work/$version"
  mkdir -p "$app"
  rsync -a --exclude=.git --exclude=target --exclude=.nsh \
    --exclude=Cargo.lock --exclude=nsh.lock "$root/" "$app/"
  export NSH_HOME="$app/nsh-home"

  cd "$app"
  manifest=Cargo.toml
  if [[ "$series" == 0.10 ]]; then
    manifest=adapters/nsh-010/Cargo.toml
  fi
  cargo generate-lockfile --manifest-path "$manifest"
  cargo update --manifest-path "$manifest" -p nsh-core --precise "$version"
  cargo test --locked --manifest-path "$manifest"

  cd demo
  "$cli" add --path ..
  "$cli" check
  for spec in App.test.tsx platform/Render.test.ts platform/Voice.test.ts platform/Ring.test.ts platform/Beam.test.ts; do
    "$cli" test --target macos "$spec"
  done
  for lock in .nsh/rust-describe/Cargo.lock .nsh/rust/Cargo.lock; do
    cores=$(awk '$0 == "name = \"nsh-core\"" { getline; gsub(/.*= \"|\"$/, ""); print }' "$lock")
    if [[ "$cores" != "$version" ]]; then
      printf 'Expected only nsh-core %s in the host; got:\n%s\n' "$version" "$cores" >&2
      exit 1
    fi
  done
)

check_series "$1" 0.9
check_series "$2" 0.10
