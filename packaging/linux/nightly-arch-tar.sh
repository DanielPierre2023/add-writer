#!/usr/bin/env bash
# Stage the ADD Writer Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.add-writer-nightly"
mv "$stage/bin/add-writer" "$stage/bin/.add-writer-nightly/add-writer"
cp "$here/nightly-launcher.sh" "$stage/bin/add-writer"
chmod 755 "$stage/bin/add-writer"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
