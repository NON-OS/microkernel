#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The include mark of an [exclude] entry (patches/include-mark.patch), held
# on this host with a runner build.sh made for it (CC=cc):
#   userland/nonos_js/test262/check-exclude.sh OUT
# A tree of three tests, one directory excluded and one directory inside it
# taken back with "!", run from another directory as NONOS runs it
# (-c /pkg/test262.conf), and from the directory of the config as Linux
# runs it: both must exclude one test and run two.
set -euo pipefail
RUNNER="$(cd "${1:?OUT}" && pwd)/bin/run-test262"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "check-exclude: $*" >&2; exit 1; }

mkdir -p "$WORK/pkg/t/harness" "$WORK/pkg/t/test/staging/kept" "$WORK/pkg/t/test/staging/dropped" "$WORK/away"
: > "$WORK/pkg/t/harness/assert.js"
: > "$WORK/pkg/t/harness/sta.js"
for f in staging/kept/a.js staging/kept/b.js staging/dropped/c.js; do
	printf '/*---\nflags: [noStrict]\n---*/\n' > "$WORK/pkg/t/test/$f"
done
cat > "$WORK/pkg/t.conf" <<'CONF'
[config]
harnessdir=t/harness
[exclude]
t/test/staging/
!t/test/staging/kept/
CONF
want="Result: 0/2 errors, 1 excluded"
got="$(cd "$WORK/away" && "$RUNNER" -c "$WORK/pkg/t.conf" -d "$WORK/pkg/t/test" 2>&1 | grep -o 'Result: .*' || true)"
[ "$got" = "$want" ] || fail "run from another directory: '$got', not '$want'"
got="$(cd "$WORK/pkg" && "$RUNNER" -c t.conf -d t/test 2>&1 | grep -o 'Result: .*' || true)"
[ "$got" = "$want" ] || fail "run from the directory of the config: '$got', not '$want'"
echo "check-exclude: the include mark holds from either directory"
