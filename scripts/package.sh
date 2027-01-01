#!/usr/bin/env bash
# Puts the release build, already made, in dist/ with what it takes to install it without Rust.
set -euo pipefail
cd "$(dirname "$0")/.."
version="$(sed -n '/^\[package\]/,/^\[/{s/^version = "\(.*\)"/\1/p}' nsh/Cargo.toml)"
name="aymur-$version-x86_64-linux"
rm -rf dist
# The same folders as in the repository: scripts/install.sh finds the files in both.
install -Dm755 "${CARGO_TARGET_DIR:-nsh/target}/release/aymur" "dist/$name/aymur"
install -Dm755 -t "dist/$name/scripts" scripts/install.sh scripts/install-access.sh
install -Dm644 -t "dist/$name/assets" assets/icon.svg assets/icon-16.svg
install -Dm644 LICENSE "dist/$name/LICENSE"
install -Dm644 nsh/assets/fonts/OFL.txt "dist/$name/LICENSE-Commissioner.txt"
tar -C dist --sort=name --owner=0 --group=0 --numeric-owner -czf "dist/$name.tar.gz" "$name"
rm -r "dist/${name:?}"
cd dist
sha256sum "$name.tar.gz" | tee SHA256SUMS
tar -tzf "$name.tar.gz"
