#!/usr/bin/env bash
# Prints the CHANGELOG.md section of the version asked for. Fails if there is none, or if it has no items.
set -euo pipefail
version="${1:?usage: release-notes.sh <version>}"
file="$(dirname "$0")/../CHANGELOG.md"
notes="$(awk -v t="## [$version]" '
  index($0, t) == 1 { inside = 1; next }
  inside && (/^## \[/ || /^\[(Unreleased|[0-9]+\.[^]]*)\]: /) { exit }
  inside { print }
' "$file")"
if ! grep -q '^- ' <<< "$notes"; then
  echo "CHANGELOG.md has no [$version] section with items" >&2
  exit 1
fi
printf '%s\n' "$notes"
