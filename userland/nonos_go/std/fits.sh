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

# Whether the packages given build into one go-std program that fits:
# for NONOS on x86_64 (native and at most 16 MiB) and for Linux, whose
# program must reach its main, as a flag two packages define, or a cycle
# of their tests, stops it in its start. Prints nothing when it fits, else
# one line with the reason; plan.sh calls it.
#   fits.sh NONOS_GO_OUT OUT PKG...
set -uo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
out="$1" work="$2"
shift 2
log="$work/fits.log"
mkdir -p "$work"
for target in x86_64 linux; do
	if ! GO_STD_PACKAGES="$*" bash "$HERE/build.sh" "$out" "$work" 0 "$target" > "$log" 2>&1; then
		if grep -q 'import cycle not allowed' "$log"; then
			echo "its tests import a package that imports it, which one program holds once (import cycle)"
			exit 1
		fi
		if grep -q 'use of internal package' "$log"; then
			echo "an internal package of a tree of its own, which go-std, outside that tree, cannot import"
			exit 1
		fi
		grep -v '^#' "$log" | grep -m 1 -E 'over the|error|cannot|not|traps' | sed 's|^.*/src/||' ||
			echo "the $target program does not build"
		exit 1
	fi
done
started="$(GO_STD_ROOT="$work" "$work/go-std-linux" -1 2>&1 | grep -m 1 -E 'usage|panic|redefined')"
case "$started" in
*usage*) ;;
*"no such file"*)
	echo "its tests read files of their directory as the program starts, before go-std enters any package directory"
	exit 1 ;;
*) echo "the Linux program stops before its main: ${started:-no output}"; exit 1 ;;
esac
