#!/usr/bin/env bash
# Build the Go toolchain with the NONOS port (GOOS=nonos, GOARCH=amd64 and arm64):
# the go1.27.4 release source with the patches in patches/ applied, built
# by an existing Go toolchain on the build machine. The result is an
# ordinary Go installation for the build machine that also targets NONOS:
#
#   GOOS=nonos GOARCH=amd64 $OUT/go/bin/go build -o prog .
#
# gives a static PIE that runs as a NONOS capsule; GOARCH=arm64 gives the
# aarch64 one. One toolchain serves both machines, so there is one out-dir.
#
#   userland/nonos_go/build.sh [out-dir [arch...]]   (default target/nonos_go)
#
# arch names the machines to build the standard library and the native check
# for: x86_64, aarch64, or both, which is the default.
# GOROOT_BOOTSTRAP names the build machine Go, go1.24.6 or later; without
# it the go on PATH is used. GO_SRC_TARBALL names the go1.27.4 source
# tarball instead of fetching it (the Nix build gives both).
# Output: $OUT/go, the toolchain, and $OUT/go/VERSION naming the release.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
OUT="${1:-$ROOT/target/nonos_go}"
ARCHES=("${@:2}")
[ ${#ARCHES[@]} -gt 0 ] || ARCHES=(x86_64 aarch64)
for a in "${ARCHES[@]}"; do
	case "$a" in x86_64|aarch64) ;; *) echo "build.sh: no port for $a (x86_64, aarch64)" >&2; exit 2 ;; esac
done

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
	[ -f "$2" ] || { curl -fsSL --retry 5 --retry-delay 10 -o "$2.part" "$1"; mv "$2.part" "$2"; }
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
	# The runner of go-test and the rules of the tools on nonos (patch 0024)
	# decide the same on any machine: their tests run here, first.
	step "$OUT/log/nonosrun.log" ../bin/go test -count=1 cmd/go/internal/nonosrun cmd/internal/objabi
	step "$OUT/log/nonoslink.log" ../bin/go test -count=1 -run Nonos cmd/link/internal/ld
	# The NONOS standard library must compile for each architecture before
	# the toolchain counts as built: every package with code outside its
	# tests.
	for a in "${ARCHES[@]}"; do
		arch=amd64; [ "$a" = x86_64 ] || arch=arm64
		pkgs="$(GOOS=nonos GOARCH=$arch ../bin/go list -e -f '{{if .GoFiles}}{{.ImportPath}}{{end}}' std)"
		# shellcheck disable=SC2086
		GOOS=nonos GOARCH=$arch step "$OUT/log/std-$arch.log" ../bin/go build $pkgs
		# Native or not built: test/native for this machine is a static PIE
		# with only relative relocations whose every trap (syscall, or svc
		# on aarch64, read with llvm-objdump) is in an entry of the port.
		mkdir -p "$OUT/native"
		(cd "$HERE/test/native" && GOOS=nonos GOARCH=$arch "$OUT/go/bin/go" build -o "$OUT/native/go_native-$a" .)
		bash "$ROOT/tools/nonos-native-check" program "$a" "$OUT/native/go_native-$a" --traps "$HERE/test/traps-$a.txt"
	done
)
echo "build.sh: $("$OUT/go/bin/go" version) in $OUT/go"
