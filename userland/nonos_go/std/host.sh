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

# The Linux reference of go-std: every batch of batches.txt built for
# linux/amd64 on the build machine (build.sh ... linux) and run to its end
# as NONOS runs it, round after round of go-std resume, each batch in a new
# directory, with an environment of its own and no go on its PATH, and
# with GODEBUG=asyncpreemptoff=1: NONOS delivers no signal, so its runtime
# preempts a goroutine only at a call, and the reference does the same. The
# records of all batches (RUN, PASS, FAIL, CRASH, SKIP) then one SUMMARY of
# them all go to OUT (default userland/nonos_go/test/go-std.expected).
#   host.sh NONOS_GO_OUT WORK [OUT]
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
go_out="$1"
work="$(mkdir -p "$2" && cd "$2" && pwd)"
out="${3:-$ROOT/userland/nonos_go/test/go-std.expected}"
n="$(cd "$ROOT/tools" && python3 -m nonos_go_std count "$HERE/batches.txt")"
: > "$work/records"
for k in $(seq 1 "$n"); do
	bash "$HERE/build.sh" "$go_out" "$work/build" "$k" linux
	run="$work/run-$k"
	rm -rf "$run"
	mkdir -p "$run/tmp"
	arg=""
	for _ in $(seq 1 200); do
		env -i HOME="$run" TMPDIR="$run/tmp" PATH=/usr/bin:/bin GO_STD_ROOT="$run" GODEBUG=asyncpreemptoff=1 \
			"$work/build/go-std-linux" $arg >> "$run/console" 2>&1 || true
		arg=resume
		! grep -q '^SUMMARY total' "$run/console" || break
	done
	grep -q '^SUMMARY total' "$run/console" || { echo "host.sh: batch $k did not end" >&2; exit 1; }
	grep -E '^(RUN|PASS|FAIL|CRASH|SKIP) ' "$run/console" >> "$work/records"
	echo "host.sh: batch $k of $n: $(grep '^SUMMARY total' "$run/console")"
	rm -rf "$run/go-std-$k"
done
awk '$1 == "PASS" { p++ } $1 == "FAIL" { f++ } $1 == "CRASH" { c++ } $1 == "SKIP" { s++ }
	{ print }
	END { printf "SUMMARY total %d pass %d fail %d crash %d timeout 0 skip %d\n", p + f + c + s, p, f, c, s }' \
	"$work/records" > "$out"
tail -n 1 "$out"
