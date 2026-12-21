#!/usr/bin/env bash
# Build the Go tools themselves as NONOS programs: cmd/go, cmd/compile,
# cmd/asm and cmd/link from the patched tree build.sh leaves, each a static
# PIE for nonos/amd64 and for nonos/arm64, laid out as the GOROOT a NONOS
# store carries:
#
#   userland/nonos_go/build-tools.sh NONOS_GO_OUT [DEST]
#
# NONOS_GO_OUT is the output directory of build.sh; DEST defaults to
# NONOS_GO_OUT/tools. Per machine ARCH it writes DEST/nonos_ARCH/go:
#
#   bin/go.elf                              the go tool
#   pkg/tool/nonos_ARCH/{compile,asm,link}.elf
#   src, pkg/include, go.env, VERSION       what `go build` reads: the
#                                           standard library sources,
#                                           without its tests and cmd
#
# and DEST/nonos_ARCH/assembly, the assembly files of the four builds. A
# program is named <name>.elf because that is the image syscall.StartProcess
# reads; the certificate, manifest and attestation trailer it reads beside
# it are for a seal to write, and this script signs nothing.
#
# Each image is then checked (tools/nonos_go_probe/check.py): a static PIE
# for its machine with relative relocations alone, and no trap into the
# kernel outside the two assembly files of the port. An image over the
# 16 MiB spawn bound of the kernel is reported on its line; the kernel does
# not start it. NONOS_GO_JOBS bounds the parallel compiles of the build.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
[ $# -ge 1 ] || { echo "usage: build-tools.sh NONOS_GO_OUT [DEST]" >&2; exit 2; }
OUT="$(cd "$1" && pwd)"
DEST="${2:-$OUT/tools}"
GO="$OUT/go/bin/go"
[ -x "$GO" ] || { echo "build-tools.sh: no $GO; run build.sh $OUT first" >&2; exit 1; }
mkdir -p "$DEST"
DEST="$(cd "$DEST" && pwd)"

unset GOARCH GOFLAGS GOROOT GOPATH
export GOOS=nonos GOCACHE="$OUT/cache" GOTOOLCHAIN=local CGO_ENABLED=0
CMDS="cmd/go cmd/compile cmd/asm cmd/link"

for arch in amd64 arm64; do
	stage="$DEST/nonos_$arch"
	root="$stage/go"
	tools="$root/pkg/tool/nonos_$arch"
	# Always a fresh layout: a file a former build left is no part of this.
	rm -rf "$stage"
	mkdir -p "$stage/bin" "$root/bin" "$tools"
	(
		cd "$OUT/go/src"
		export GOARCH=$arch
		# -trimpath: the image names no directory of the build machine, and
		# the go tool finds its tree by GOROOT. -s -w: no symbol table and no
		# DWARF, which the kernel spawn bound has no room for. cmd_go_bootstrap:
		# no module download over HTTP, checksum database or telemetry, which
		# the go-test runner turns off (GOPROXY, GOSUMDB and GOTELEMETRY off),
		# and without which go.elf for amd64 fits that bound.
		# shellcheck disable=SC2086
		"$GO" build ${NONOS_GO_JOBS:+-p "$NONOS_GO_JOBS"} -trimpath -tags cmd_go_bootstrap -ldflags='-s -w' \
			-o "$stage/bin/" $CMDS
		# shellcheck disable=SC2086
		"$GO" list -tags cmd_go_bootstrap -deps -f '{{$d := .Dir}}{{range .SFiles}}{{$d}}/{{.}}{{"\n"}}{{end}}' $CMDS |
			grep . | sort -u > "$stage/assembly"
	)
	mv "$stage/bin/go" "$root/bin/go.elf"
	for t in compile asm link; do mv "$stage/bin/$t" "$tools/$t.elf"; done
	rmdir "$stage/bin"
	tar -C "$OUT/go" -cf - --exclude=testdata --exclude='*_test.go' --exclude=src/cmd \
		src pkg/include go.env VERSION | tar -C "$root" -xf -
	(cd "$ROOT/tools" && python3 -m nonos_go_probe.check --arch "$arch" --src "$OUT/go/src" \
		--assembly "$stage/assembly" "$root/bin/go.elf" "$tools"/*.elf)
done
echo "build-tools.sh: go, compile, asm and link for nonos/amd64 and nonos/arm64 in $DEST"
