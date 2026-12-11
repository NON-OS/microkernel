#!/usr/bin/env bash
# Build the Go toolchain with the NONOS port (GOOS=nonos, GOARCH=amd64):
# the go1.27.4 release source with the patches in patches/ applied, built
# by an existing Go toolchain on the build machine. The result is an
# ordinary Go installation for the build machine that also targets NONOS:
#
#   GOOS=nonos GOARCH=amd64 $OUT/go/bin/go build -o prog .
#
# gives a static PIE that runs as a NONOS capsule.
#
#   userland/nonos_go/build.sh [out-dir]     (default target/nonos_go)
#
# GOROOT_BOOTSTRAP names the build machine Go, go1.24.6 or later; without
# it the go on PATH is used. GO_SRC_TARBALL names the go1.27.4 source
# tarball instead of fetching it (the Nix build gives both).
# Output: $OUT/go, the toolchain, and $OUT/go/VERSION naming the release.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
OUT="${1:-$ROOT/target/nonos_go}"

# go1.27.4, the sha256 of the source tarball as go.dev/dl publishes it.
GO=go1.27.4
GO_SHA=73cfb8571aec0c01177687db87163d46aa20e9779672772891aa17654d9a6099

# Runs a step with its output in LOG, and on failure shows the end of it.
step() { # LOG COMMAND...
	local log="$1"; shift
	if ! "$@" > "$log" 2>&1; then
		echo "build.sh: failed: ${*:1:3} ..." >&2
		tail -n 40 "$log" >&2
		exit 1
	fi
}

fetch() { # URL FILE SHA256
	[ -f "$2" ] || { curl -fsSL -o "$2.part" "$1"; mv "$2.part" "$2"; }
	echo "$3  $2" | sha256sum -c --quiet -
}

if [ -z "${GOROOT_BOOTSTRAP:-}" ]; then
	command -v go > /dev/null || { echo "build.sh: no go on PATH; set GOROOT_BOOTSTRAP" >&2; exit 1; }
	GOROOT_BOOTSTRAP="$(go env GOROOT)"
fi
[ -x "$GOROOT_BOOTSTRAP/bin/go" ] || { echo "build.sh: no $GOROOT_BOOTSTRAP/bin/go" >&2; exit 1; }
export GOROOT_BOOTSTRAP

mkdir -p "$OUT/dl" "$OUT/log"
TAR="${GO_SRC_TARBALL:-$OUT/dl/$GO.src.tar.gz}"
fetch "https://go.dev/dl/$GO.src.tar.gz" "$TAR" "$GO_SHA"

# Always a fresh tree: a patch applied to an already patched tree fails,
# and a tree left by an interrupted build is in no known state.
rm -rf "$OUT/go" "$OUT/go.part"
mkdir -p "$OUT/go.part"
tar -xzf "$TAR" -C "$OUT/go.part" --strip-components=1
for p in "$HERE"/patches/*.patch; do
	step "$OUT/log/patch.log" patch -d "$OUT/go.part" -p1 --forward --batch -i "$p"
done
[ "$(head -n 1 "$OUT/go.part/VERSION")" = "$GO" ] || { echo "build.sh: tarball is not $GO" >&2; exit 1; }
mv "$OUT/go.part" "$OUT/go"

# make.bash builds for the build machine; nonos/amd64 and nonos/arm64
# packages build on demand from the same tree. GOFLAGS and a GOOS in the environment would
# reach the bootstrap build, so neither is passed on.
(
	cd "$OUT/go/src"
	unset GOOS GOARCH GOFLAGS GOROOT GOPATH
	export GOCACHE="$OUT/cache" GOTOOLCHAIN=local CGO_ENABLED=0
	step "$OUT/log/make.log" bash make.bash
	# The NONOS standard library must compile for each architecture before
	# the toolchain counts as built: every package with code outside its
	# tests.
	for arch in amd64 arm64; do
		pkgs="$(GOOS=nonos GOARCH=$arch ../bin/go list -e -f '{{if .GoFiles}}{{.ImportPath}}{{end}}' std)"
		# shellcheck disable=SC2086
		GOOS=nonos GOARCH=$arch step "$OUT/log/std-$arch.log" ../bin/go build $pkgs
	done
)
echo "build.sh: $("$OUT/go/bin/go" version) in $OUT/go"
