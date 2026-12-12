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

# Write batches.txt and skips.txt anew: the std packages with tests for
# nonos/amd64, chosen by tools/nonos_go_std/select.py (with the measured
# reasons of left_out.txt, where it exists), then packed into batches that
# each build into one go-std program that fits (fits.sh).
#   plan.sh NONOS_GO_OUT WORK
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
out="$(cd "$1" && pwd)"
work="$(mkdir -p "$2" && cd "$2" && pwd)"
(cd "$out/go/src" && GOROOT="$out/go" GOOS=nonos GOARCH=amd64 CGO_ENABLED=0 GOTOOLCHAIN=local GOFLAGS= \
	../bin/go list -e -json=ImportPath,Dir,TestGoFiles,XTestGoFiles std) > "$work/listing.json"
hand=()
[ ! -f "$HERE/left_out.txt" ] || hand=(--hand "$HERE/left_out.txt")
cd "$ROOT/tools"
python3 -m nonos_go_std select "$work/listing.json" "${hand[@]}" --skips "$HERE/skips.txt" > "$work/chosen.txt"
python3 -m nonos_go_std plan "$work/chosen.txt" --fits "bash $HERE/fits.sh $out $work/fit" \
	--out "$HERE/batches.txt" --skips "$HERE/skips.txt"
