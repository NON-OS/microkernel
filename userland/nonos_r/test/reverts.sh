#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The checks of R that need the built R, each held by taking its code back
# out (the checks of tools/nonos_r are held by its test_reverts.py):
#   bash userland/nonos_r/test/reverts.sh [nonos_r-out] HOST-CC
# Each revert changes a copy of userland/nonos_r in a scratch tree (the old
# text must be found once) and runs the check that holds it, which must
# then fail: the name match of dynload.c made an always-found entry, the
# .Rout.save compare made status only and the cleanup hook of end.c
# removed (suite/check.sh on the fixture), and the 16 MiB bound of
# suite/build.sh removed (the program made larger than a bound of 1000
# bytes must then link), and nonos-shlib given back its /usr/bin/env
# (tools/nonos_r/test_shlib.py on the changed static-pkgs.sh). The port of how R starts a program is held by
# test/port.sh itself, which links R with the files of the release in
# place of the ported ones and needs port.R to fail there.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
R1="$(cd "$HERE/.." && pwd)"
ROOT="$(cd "$R1/../.." && pwd)"
[ "$#" -eq 2 ] || { echo "usage: reverts.sh nonos_r-out HOST-CC" >&2; exit 2; }
OUT="$(cd "$1" && pwd)"
HCC="$2"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_r reverts: $*" >&2; exit 1; }

# A scratch tree: userland/nonos_r copied, what it reads of the rest linked.
tree() {
	rm -rf "$WORK/t"
	mkdir -p "$WORK/t/userland"
	cp -a "$R1" "$WORK/t/userland/nonos_r"
	for d in userland/nonos_perl userland/nonos_ruby userland/nonos_lua tools; do ln -s "$ROOT/$d" "$WORK/t/$d"; done
}
change() { # FILE OLD NEW: OLD once in FILE of the scratch tree, made NEW
	python3 - "$WORK/t/userland/nonos_r/$1" "$2" "$3" <<'PY' || fail "$1 does not hold: $2"
import sys
path, old, new = sys.argv[1:]
text = open(path).read()
if text.count(old) != 1:
    sys.exit(1)
open(path, "w").write(text.replace(old, new))
PY
}
caught=0
held() { # WHAT COMMAND...: the command must fail in the scratch tree
	if "$@" > "$WORK/log" 2>&1; then
		fail "not caught: $1 (the check passed)"
	fi
	caught=$((caught + 1))
}

tree
bash "$WORK/t/userland/nonos_r/suite/check.sh" "$OUT" "$HCC" > "$WORK/log" 2>&1 ||
	{ cat "$WORK/log" >&2; fail "check.sh fails on the tree as it is"; }
change dynload.c 'if (!strcmp(path, want)) return e->init ? e : NULL;' 'return e;'
held "dynload.c" bash "$WORK/t/userland/nonos_r/suite/check.sh" "$OUT" "$HCC"
tree
change suite/case.h 'int differs = compare ? r_test_rdiff(out, save, first, sizeof first) : 0;' 'int differs = 0;'
held "the .Rout.save compare" bash "$WORK/t/userland/nonos_r/suite/check.sh" "$OUT" "$HCC"
tree
change suite/end.c '	ptr_R_CleanUp = cleanup;' ''
held "the cleanup hook" bash "$WORK/t/userland/nonos_r/suite/check.sh" "$OUT" "$HCC"
tree
change suite/build.sh 'MAX_BYTES=$((16 * 1024 * 1024))' 'MAX_BYTES=1000'
bash "$WORK/t/userland/nonos_r/suite/build.sh" nonos "$OUT/R-nonos" "$WORK/r-test" > "$WORK/log" 2>&1 &&
	fail "a program over the bound linked with the bound in place"
grep -q 'over the 16 MiB' "$WORK/log" || { cat "$WORK/log" >&2; fail "the bound did not refuse it"; }
change suite/build.sh '[ "$size" -le "$MAX_BYTES" ] || fail' ': || fail'
bash "$WORK/t/userland/nonos_r/suite/build.sh" nonos "$OUT/R-nonos" "$WORK/r-test" > "$WORK/log" 2>&1 ||
	{ cat "$WORK/log" >&2; fail "without the bound the program did not link"; }
caught=$((caught + 1))
tree
change static-pkgs.sh "printf '#!%s\\n' \"\$sh_path\"" "printf '#!/usr/bin/env bash\\n'"
held "the shebang of nonos-shlib" env -C "$ROOT/tools" NONOS_R_STATIC_PKGS="$WORK/t/userland/nonos_r/static-pkgs.sh" \
	python3 -m unittest -q nonos_r.test_shlib
echo "nonos_r reverts: $caught of 5 caught (dynload.c, the .Rout.save compare, the cleanup hook, the 16 MiB bound, the shebang of nonos-shlib)"
