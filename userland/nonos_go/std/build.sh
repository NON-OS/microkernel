#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

# go-std: batch K of the standard library tests built into one program.
#   build.sh NONOS_GO_OUT OUT K [x86_64|aarch64|linux]
# NONOS_GO_OUT is the out-dir of userland/nonos_go/build.sh. The packages
# are batch K of batches.txt; batch 1 also carries the packages skips.txt
# leaves out, which its first round prints as SKIP records. The program,
# OUT/go-std (OUT/go-std-linux for linux, the reference built for
# linux/amd64 on the build machine), is a static PIE of at most 16 MiB,
# what the kernel loads (ELF_MAX, src/syscall/microkernel/capsule_load/
# bounds.rs), and, for NONOS, held to tools/nonos-native-check with the
# trap list of the port: no function outside its entries traps.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
[ $# -ge 3 ] || { sed -n '18,19p' "$0" >&2; exit 2; }
GOROOT_NONOS="$(cd "$1/go" && pwd)"
OUT="$(mkdir -p "$2" && cd "$2" && pwd)"
K="$3" ARCH="${4:-x86_64}"
case "$ARCH" in
	x86_64) GOOS=nonos GOARCH=amd64 BIN=go-std ;;
	aarch64) GOOS=nonos GOARCH=arm64 BIN=go-std ;;
	linux) GOOS=linux GOARCH=amd64 BIN=go-std-linux ;;
	*) echo "build.sh: no target $ARCH (x86_64, aarch64, linux)" >&2; exit 2 ;;
esac
ELF_MAX=$((16 * 1024 * 1024))
GO="$GOROOT_NONOS/bin/go"
export GOROOT="$GOROOT_NONOS" GOTOOLCHAIN=local CGO_ENABLED=0 GOFLAGS= GOCACHE="${GOCACHE:-$OUT/cache}"

# GO_STD_PACKAGES, a list of packages, stands for the batch when plan.sh
# tries one.
pkgs="${GO_STD_PACKAGES:-$(cd "$ROOT/tools" && python3 -m nonos_go_std batch "$HERE/batches.txt" "$K")}"
skips=""
[ "$K" != 1 ] || skips="${GO_STD_SKIPS_FILE:-$HERE/skips.txt}"
(cd "$HERE/gen" && GOOS= GOARCH= "$GO" build -o "$OUT/gen" .)
work="$OUT/work-$ARCH-$K"
rm -rf "$work"
mkdir -p "$work"
# shellcheck disable=SC2086
GOOS=$GOOS GOARCH=$GOARCH GO_STD_SKIPS="$skips" "$OUT/gen" "$GOROOT_NONOS" "$work" "$HERE" $pkgs
# timetzdata: the time zone database in the program, as NONOS has no
# /usr/share/zoneinfo and the time tests load zones in their start.
GOOS=$GOOS GOARCH=$GOARCH "$GO" build -overlay "$work/overlay.json" -trimpath -tags timetzdata \
	-ldflags="-w -X testing.testBinary=1 -X main.batch=$K" -o "$OUT/$BIN.part" testing/nonosstd
size="$(stat -c %s "$OUT/$BIN.part")"
if [ "$size" -gt "$ELF_MAX" ]; then
	echo "build.sh: batch $K is $size bytes, over the $ELF_MAX the kernel loads" >&2
	exit 1
fi
if [ "$GOOS" = nonos ]; then
	bash "$ROOT/tools/nonos-native-check" program "$ARCH" "$OUT/$BIN.part" --traps "$HERE/../test/traps-$ARCH.txt"
fi
mv "$OUT/$BIN.part" "$OUT/$BIN"
rm -rf "$work"
echo "build.sh: $OUT/$BIN, batch $K, $(echo $pkgs | wc -w) packages, $size bytes"
