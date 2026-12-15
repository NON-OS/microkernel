#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Build the proof program of the Go port for NONOS, native or not built:
#
#   userland/capsule_go_proof/build.sh GO OUT [arch]
#
# GO is the go command of the port (userland/nonos_go/build.sh), OUT the
# program to write, arch x86_64 (the default, GOARCH=amd64) or aarch64
# (GOARCH=arm64). GOCACHE is read as set. The program reaches OUT only once
# tools/nonos-native-check holds it: a static PIE for the machine with only
# relative relocations, every trap into the kernel in one of the entries of
# the port that userland/nonos_go/test/traps-<arch>.txt names, and carries
# the pin table of those traps (adr/0008).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
GO="${1:?GO}" OUT="${2:?OUT}" ARCH="${3:-x86_64}"
case "$ARCH" in
	x86_64) GOARCH=amd64 ;;
	aarch64) GOARCH=arm64 ;;
	*) echo "capsule_go_proof: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
case "$GO" in /*) ;; *) GO="$PWD/$GO" ;; esac
case "$OUT" in /*) ;; *) OUT="$PWD/$OUT" ;; esac
mkdir -p "$(dirname "$OUT")"
rm -f "$OUT"
(cd "$HERE/src" && GOOS=nonos GOARCH=$GOARCH CGO_ENABLED=0 GOTOOLCHAIN=local GOFLAGS='' \
	"$GO" build -trimpath -buildvcs=false -o "$OUT.unchecked" .)
bash "$ROOT/tools/nonos-native-check" program "$ARCH" "$OUT.unchecked" \
	--traps "$ROOT/userland/nonos_go/test/traps-$ARCH.txt" --pins "$OUT.pins" || { rm -f "$OUT.unchecked"; exit 1; }
bash "$ROOT/tools/nonos-native-check" pins "$ARCH" "$OUT.unchecked" "$OUT.pins" || { rm -f "$OUT.unchecked" "$OUT.pins"; exit 1; }
rm -f "$OUT.pins"
mv "$OUT.unchecked" "$OUT"
