#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Linux reference of cc-test: the runner of userland/nonos_llvm/cc with
# the clang of the build machine (test/drive_spawn.c) in place of the carried
# one, the same steps and the same files, each program a static PIE of the
# C library of the build machine.
#
#   userland/nonos_llvm/test/host.sh OUT
# CC_TEST_CLANG names the clang (default clang); NONOS_SRC_CACHE the
# directory the pinned amalgamation is fetched into. CC_TEST_SQLITE_BUILD is
# the OUT of `userland/nonos_llvm/sqlite/build.sh OUT host`: its libraries
# are carried and its drive tree is the one the SQLite steps read. The
# SQLite suite ends its run when root writes a file of mode 0000
# (test/attach.test:768 of the release): run by root, the runner runs as
# nobody (setpriv), OUT is given to nobody, and OUT and the drive tree must
# be where nobody can reach them. The records go to OUT/cc-test.log; the run
# is OUT/run, made by the runner with one exclusive mkdir and removed at its
# end, so an OUT/run already there ends the run with exit 2 and nothing
# written. The exit is that of the runner.
set -euo pipefail
[ $# -eq 1 ] || { echo "usage: host.sh OUT" >&2; exit 2; }
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
mkdir -p "$1"
OUT="$(cd "$1" && pwd)"
CC_DIR="$HERE/../cc"
(cd "$ROOT/tools" && python3 -m nonos_llvm sqlite "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}" "$OUT/src" > /dev/null &&
	python3 -m nonos_llvm.pack "$OUT/cc-test.pack" --sources "$OUT/src" --test "$HERE" \
		--sqlite "${CC_TEST_SQLITE_BUILD:?name the out directory of sqlite/build.sh host}" > /dev/null)
"${CC_TEST_CLANG:-clang}" -O2 -Wall -Wextra -I "$CC_DIR" -I "$ROOT/userland/nonos_ruby/suite" \
	-DCC_TEST_PACK="\"$OUT/cc-test.pack\"" -o "$OUT/cc-test-linux" \
	"$CC_DIR/runner.c" "$CC_DIR/steps.c" "$CC_DIR/steps_run.c" "$CC_DIR/child.c" "$CC_DIR/elf.c" "$CC_DIR/pack.c" "$CC_DIR/sqlite.c" "$CC_DIR/links.c" \
	"$HERE/drive_spawn.c" "$HERE/mark_host.c"
AS=()
if [ "$(id -u)" = 0 ]; then
	chown nobody "$OUT"
	AS=(setpriv --reuid=nobody --regid="$(id -g nobody)" --clear-groups)
fi
CC_TEST_HOST=1 CC_TEST_SQLITE="$CC_TEST_SQLITE_BUILD/drive/sqlite" CC_TEST_WORK="$OUT/run" \
	"${AS[@]}" "$OUT/cc-test-linux" > "$OUT/cc-test.log" 2> "$OUT/cc-test.err" && rc=0 || rc=$?
cat "$OUT/cc-test.log"
exit "$rc"
