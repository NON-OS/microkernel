#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The default mode of the landing lane (land.sh, LAND_MODE=main) against a
# bare repository on disk: the fast path, two landers at once, a main moved
# while the gate ran, a main that never stops moving, a failed gate and one
# that prints ready while it fails, a unit that does not descend from main,
# no ref but main ever written, and a default gate that is in the tree.
#
#   nonos-ci/land_test_main.sh
set -uo pipefail
here="$(dirname "$(readlink -f "$0")")"
t="$(mktemp -d "${TMPDIR:-/tmp}/land-main-XXXXXX")"
trap 'rm -rf -- "${t:?}"' EXIT
fails=0
ok() { echo "land_test_main: ok   $1"; }
bad() { echo "land_test_main: FAIL $1"; fails=$((fails + 1)); }
# The default gate names a script that is in the tree, so a land without
# LAND_GATE runs a gate and never fails for want of one.
default_gate="$(sed -n 's/.*"${LAND_GATE:=bash \([^}]*\)}".*/\1/p' "$here/land.sh")"
[ -n "$default_gate" ] && [ -f "$here/../$default_gate" ] && ok "the default gate $default_gate exists" || bad "the default gate '$default_gate' is not in the tree"
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
export LAND_GATE="bash $t/gate.sh"
cat >"$t/gate.sh" <<'EOF'
echo x >>"$GATE_COUNT"
[ -z "${GATE_FAILS:-}" ] || exit 1
# A gate that says it is ready and fails: only its exit status may count.
[ -z "${GATE_LIES:-}" ] || { echo "local-checks: pass (1 commits)"; exit 1; }
# A unit that no longer descends from main: HEAD becomes a parentless commit.
[ -z "${GATE_ORPHAN:-}" ] || git reset -q --hard "$(git commit-tree "HEAD^{tree}" -m orphan)"
sleep "${GATE_SLEEP:-0}"
# A main that never stops moving: every gate run lands another commit first.
if [ -n "${GATE_PUSHES:-}" ]; then
    n=$(wc -l <"$GATE_COUNT")
    (cd "$GATE_PUSHES" && git commit -q --allow-empty -m "other $n" && git push -q origin HEAD:main)
fi
EOF

git init -q --bare -b main "$t/origin.git"
git clone -q "$t/origin.git" "$t/seed" 2>/dev/null
(cd "$t/seed" && echo 0 >f && git add f && git commit -qm seed && git push -q origin main)
clone() { git clone -q "$t/origin.git" "$t/$1" && (cd "$t/$1" && echo "$1" >"$1" && git add "$1" && git commit -qm "$1"); }
land() { (cd "$t/$1" && GATE_COUNT="$t/$1.count" bash "$here/land.sh" .) >"$t/$1.out" 2>&1; }
gates() { wc -l <"$t/$1.count" 2>/dev/null || echo 0; }
main_has() { git -C "$t/origin.git" cat-file -e "main:$1" 2>/dev/null; }
only_main() { [ "$(git -C "$t/origin.git" for-each-ref --format='%(refname)')" = refs/heads/main ]; }

clone a
if land a && main_has a && [ "$(gates a)" = 1 ] && only_main; then ok "fast path: one gate, landed, no ref but main"; else bad "fast path"; cat "$t/a.out"; fi

clone b
clone c
GATE_SLEEP=2 land b &
pb=$!
GATE_SLEEP=2 land c &
pc=$!
wait $pb; rb=$?
wait $pc; rc=$?
if [ $rb = 0 ] && [ $rc = 0 ] && main_has b && main_has c && only_main; then ok "two at once: both landed"; else bad "two at once ($rb $rc)"; cat "$t/b.out" "$t/c.out"; fi
if [ $(($(gates b) + $(gates c))) = 3 ]; then ok "two at once: the later one gated again on the moved main"; else bad "gate count $(gates b) $(gates c)"; fi

clone d
clone e
(cd "$t/d" && GATE_COUNT="$t/d.count" GATE_PUSHES="$t/e" LAND_TRIES=3 bash "$here/land.sh" .) >"$t/d.out" 2>&1
rd=$?
if [ $rd = 1 ] && ! main_has d && main_has e && [ "$(gates d)" = 3 ] && grep -q "3 pushes refused" "$t/d.out"; then
    ok "a main that never stops: three gated tries, nothing overwritten, gave up"
else
    bad "never-stopping main ($rd, $(gates d) gates)"; cat "$t/d.out"
fi
# The log is read whole first: under pipefail a grep -q that stops early
# leaves git log a SIGPIPE, and the line reads as missing.
subjects="$(git -C "$t/origin.git" log --format=%s main)"
grep -qx "other 1" <<<"$subjects" && ok "every commit that landed meanwhile is still on main" || bad "a commit of another was lost"

clone g
GATE_FAILS=1 land g; rg=$?
[ $rg = 1 ] && ! main_has g && ok "a failed gate lands nothing" || { bad "failed gate ($rg)"; cat "$t/g.out"; }

clone l
GATE_LIES=1 land l; rl=$?
[ $rl = 1 ] && ! main_has l && ok "a gate that prints ready and fails lands nothing" || { bad "lying gate ($rl)"; cat "$t/l.out"; }

clone h
before="$(git -C "$t/origin.git" rev-parse main)"
GATE_ORPHAN=1 land h; rh=$?
after="$(git -C "$t/origin.git" rev-parse main)"
if [ $rh = 1 ] && [ "$before" = "$after" ] && grep -q "does not descend from main" "$t/h.out"; then
    ok "a unit not descending from main: refused before any push, main unchanged"
else
    bad "non-descendant ($rh)"; cat "$t/h.out"
fi
! grep -q -- "--force" "$here/land.sh" "$here/land-lock.sh" && ok "no forced push to main anywhere" || bad "a forced push remains"

[ $fails = 0 ] && echo "land_test_main: all passed" || echo "land_test_main: $fails failed"
[ $fails = 0 ]
