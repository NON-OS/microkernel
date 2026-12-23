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

# The runner of go-std held to its fixture, check/records.expected: a
# program of three small packages built for linux/amd64 with two packages
# left out, run on the build machine through a first run, a run already
# done, a resume after a package that ended the process, a batch that
# stops, a start past the end, a bad argument and a start by a test;
# the generator held to its tests (gen/gen_test.go); and the tail of
# a failed test the runner prints, held to runner/output_test.go, run
# alone as the runner builds only inside the overlay.
#   check.sh NONOS_GO_OUT WORK
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
go_out="$1"
work="$(mkdir -p "$2" && cd "$2" && pwd)"
(cd "$HERE/gen" && GOOS= GOARCH= GOFLAGS= "$go_out/go/bin/go" test -count=1 .)
tail_dir="$work/output-test"
rm -rf "$tail_dir"
mkdir -p "$tail_dir"
cp "$HERE/runner/output.go" "$HERE/runner/output_test.go" "$tail_dir"
printf 'module gostdoutput\n\ngo 1.24\n' > "$tail_dir/go.mod"
(cd "$tail_dir" && GOOS= GOARCH= GOFLAGS= "$go_out/go/bin/go" test -count=1 .)
printf 'a/net needs the network\nb/spawn starts a process\n' > "$work/skips"
GO_STD_PACKAGES="container/list container/ring unicode/utf16" GO_STD_SKIPS_FILE="$work/skips" \
	bash "$HERE/build.sh" "$go_out" "$work/build" 1 linux > /dev/null
root="$work/root"
rm -rf "$root"
mkdir -p "$root"
go_std() { # ENV... -- ARG...
	local e=()
	while [ "$1" != -- ]; do e+=("$1"); shift; done
	shift
	local code=0
	echo "> go-std${*:+ $*}"
	env -i PATH=/usr/bin:/bin GO_STD_ROOT="$root" "${e[@]}" "$work/build/go-std-linux" "$@" > "$work/one" 2>&1 ||
		code=$?
	grep -v '^$' "$work/one" || true
	echo "> exit $code"
}
{
	go_std --
	go_std -- resume
	printf '%6d r %6d %6d %6d\n' 1 1 0 0 > "$root/go-std-1.at"
	rm -f "$root/go-std-1.done"
	go_std -- resume
	go_std GO_STD_BATCH_SECONDS=0 -- 0
	go_std -- resume
	go_std -- 3
	go_std -- 4
	go_std -- -test.run=TestX
	go_std GO_STD_RUNNING=1 --
} > "$work/records"
diff -u "$HERE/check/records.expected" "$work/records"
echo "check.sh: the runner holds to its fixture, $(grep -c '^> go-std' "$work/records") runs"
