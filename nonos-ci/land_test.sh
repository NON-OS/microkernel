#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The landing lane (land.sh) against a bare repository on disk standing in
# for the remote: the fast path, two and three landers at once, main moving
# under a pre-gated unit, an expired and a live foreign lock, a stale ticket,
# a holder ended mid-gate, and two takers racing for one lock.
#
#   nonos-ci/land_test.sh
set -uo pipefail
here="$(dirname "$(readlink -f "$0")")"
t="$(mktemp -d "${TMPDIR:-/tmp}/land-test-XXXXXX")"
trap 'rm -rf -- "${t:?}"' EXIT
fails=0
ok() { echo "land_test: ok   $1"; }
bad() { echo "land_test: FAIL $1"; fails=$((fails + 1)); }
export LAND_MODE=lock LAND_POLL=1 LAND_CLOCK="$t/clock" GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
date +%s >"$t/clock"
export LAND_GATE="bash $t/gate.sh" GATE_SLOW="$t/slow"
cat >"$t/gate.sh" <<'EOF'
echo x >>"$GATE_COUNT"
sleep "${GATE_SLEEP:-0}"
[ -e "$GATE_SLOW" ] && sleep 30
[ ! -e "$PWD/.gate-fails" ]
EOF

git init -q --bare -b main "$t/origin.git"
git clone -q "$t/origin.git" "$t/seed" 2>/dev/null
(cd "$t/seed" && echo 0 >f && git add f && git commit -qm seed && git push -q origin main)
clone() { git clone -q "$t/origin.git" "$t/$1" && (cd "$t/$1" && echo "$1" >"$1" && git add "$1" && git commit -qm "$1"); }
land() { (cd "$t/$1" && GATE_COUNT="$t/$1.count" bash "$here/land.sh" .) >"$t/$1.out" 2>&1; }
gates() { wc -l <"$t/$1.count" 2>/dev/null || echo 0; }
main_has() { git -C "$t/origin.git" cat-file -e "main:$1" 2>/dev/null; }
lane_empty() { [ -z "$(git -C "$t/origin.git" for-each-ref refs/landing)" ]; }
. "$here/land-lib.sh"

clone a
if land a && main_has a && [ "$(gates a)" = 1 ] && lane_empty; then ok "fast path: one gate, landed, lane left empty"; else bad "fast path"; cat "$t/a.out"; fi

clone b
clone c
GATE_SLEEP=2 land b &
pb=$!
GATE_SLEEP=2 land c &
pc=$!
wait $pb; rb=$?
wait $pc; rc=$?
if [ $rb = 0 ] && [ $rc = 0 ] && main_has b && main_has c && lane_empty; then ok "two at once: both landed, lane empty"; else bad "two at once ($rb $rc)"; cat "$t/b.out" "$t/c.out"; fi
if [ $(($(gates b) + $(gates c))) = 3 ]; then ok "two at once: the second gated again on the moved main"; else bad "gate count $(gates b) $(gates c)"; fi

clone d
clone e
(cd "$t/e" && git push -q origin HEAD:main) # main moves under d before d holds the lock
(cd "$t/d" && git fetch -q && git rebase -q origin/main) >/dev/null
GATE_SLEEP=1 land d
if main_has d && main_has e && lane_empty; then ok "moved main: rebased and landed on top"; else bad "moved main"; cat "$t/d.out"; fi

clone f
cd "$t/f" || exit 1
base="$(git ls-remote origin refs/heads/main | cut -f1)"
old="$(object "$base" owner=gone taken=1 expires=2 base="$base")"
cas "$LOCK" "" "$old"
land f && main_has f && lane_empty && grep -q "broke an expired lock" "$t/f.out" && ok "expired lock: broken, then landed" || { bad "expired lock"; cat "$t/f.out"; }

clone g
cd "$t/g" || exit 1
live="$(object "$base" owner=other taken="$(now)" expires=$(($(now) + 2700)) base="$base")"
cas "$LOCK" "" "$live"
LAND_WAIT=3 land g; rg=$?
if [ $rg = 75 ] && ! main_has g && [ "$(remote_sha "$LOCK")" = "$live" ]; then ok "live lock: waited, left it, gave up"; else bad "live lock ($rg)"; cat "$t/g.out"; fi
echo $(($(now) + 2701)) >"$t/clock"
land g && main_has g && ok "live lock: taken once its time passed" || { bad "after expiry"; cat "$t/g.out"; }

clone h
cd "$t/h" || exit 1
stale="$(object "$base" owner=dead seen=1)"
cas "$QUEUE/000000000000001-dead" "" "$stale"
land h && main_has h && lane_empty && ok "stale ticket ahead: dropped, then landed" || { bad "stale ticket"; cat "$t/h.out"; }

clone i
cd "$t/i" || exit 1
base="$(git ls-remote origin refs/heads/main | cut -f1)"
live="$(object "$base" owner=other taken="$(now)" expires=$(($(now) + 2700)) base="$base")"
cas "$LOCK" "" "$live"
GATE_COUNT="$t/i.count" bash "$here/land.sh" "$t/i" >"$t/i.out" 2>&1 &
pi=$!
for _ in $(seq 100); do grep -q "queued as" "$t/i.out" && break; sleep 0.2; done
clone j
(cd "$t/j" && git push -q origin HEAD:main) # main moves, so i gates again under the lock
touch "$t/slow"
echo $(($(now) + 2701)) >"$t/clock"
for _ in $(seq 100); do grep -q "gate again" "$t/i.out" && break; sleep 0.2; done
held="$(remote_sha "$LOCK")"
kill -TERM $pi
wait $pi 2>/dev/null
rm -f "$t/slow"
if [ -n "$held" ] && [ "$held" != "$live" ] && lane_empty && ! main_has i; then
    ok "holder ended mid-gate: the trap left the lane empty, nothing landed"
else
    bad "holder ended mid-gate"; cat "$t/i.out"; git -C "$t/origin.git" for-each-ref refs/landing
fi

base="$(git -C "$t/origin.git" rev-parse main)"
git -C "$t/a" fetch -q origin main
wins=0
for n in 1 2 3; do (cd "$t/a" && o="$(object "$base" owner=$n)" && cas "$LOCK" "" "$o") & done
for j in $(jobs -p); do wait "$j" && wins=$((wins + 1)); done
[ $wins = 1 ] && ok "three takers at once: one lock" || bad "three takers: $wins won"

[ $fails = 0 ] && echo "land_test: all passed" || echo "land_test: $fails failed"
[ $fails = 0 ]
