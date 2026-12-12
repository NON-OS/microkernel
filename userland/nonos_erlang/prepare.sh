#!/usr/bin/env bash
# The build tree of both builds (build.sh, host.sh), from the pinned
# release:
#   userland/nonos_erlang/prepare.sh TREE DEST
# A copy of TREE in DEST with forker.patch applied, the one change made to
# the source: where fork fails, the emulator runs on without
# erl_child_setup and every port program it would start fails with the
# errno of that fork. lib/SKIP-APPLICATIONS names every application of lib/
# that apps.txt does not.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
TREE="$1" DEST="$2"
rm -rf "$DEST"
cp -Rp "$TREE" "$DEST"
patch -d "$DEST" -p1 --forward --batch --quiet -F 0 -i "$HERE/forker.patch"
mapfile -t keep < <(grep -v '^#' "$HERE/apps.txt")
for app in "${keep[@]}"; do
	[ -d "$DEST/lib/$app" ] || { echo "nonos_erlang: no application $app in the release" >&2; exit 1; }
done
for d in "$DEST"/lib/*/; do
	app="$(basename "$d")"
	printf '%s\n' "${keep[@]}" | grep -qx "$app" || echo "$app"
done > "$DEST/lib/SKIP-APPLICATIONS"
