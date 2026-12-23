#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The landing lane: a unit lands on main only after the full gate on
# exactly the main it lands on. Two modes, both starting with
#   1. Pre-gate: rebase on main and run the gate (the long part).
# The default, LAND_MODE=main, needs nothing but main: the push is a plain
# fast-forward of the main it was gated on, never a forced push, and the
# unit is refused here if it does not descend from that main; when main
# moved, it fetches, rebases, runs the gate again and pushes again, at most
# LAND_TRIES times. With
# LAND_MODE=lock, for a remote that takes refs under LAND_NS (land-lock.sh):
#   2. Take a ticket in the queue (LAND_NS/queue), refreshed while waiting.
#   3. Oldest ticket and no live lock: take LAND_NS/lock (expires after
#      LAND_HOLD), and drop the ticket. An expired lock is broken first.
#   4. Main unchanged since the pre-gate: push at once. Moved: rebase, renew
#      the lock once (LAND_RENEW), run the gate again, push.
#   5. The push to main is the same plain fast-forward, and the lock is
#      released on every exit (trap), or else expires.
#
#   nonos-ci/land.sh [worktree]   LAND_GATE: the gate (nonos-ci/ci-local.sh,
#                                 local-checks against NONOS_CI_BASE, default
#                                 origin/main, then every Linux CI job)
#                                 LAND_MODE: main (default) or lock
#                                 LAND_TRIES: pushes in main mode (6)
#                                 LAND_POLL: seconds between looks (20)
#                                 LAND_WAIT: give up after this many (none)
set -uo pipefail
cd "${1:-.}" || exit 1
here="$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")"
# shellcheck source=nonos-ci/land-lib.sh
. "$here/land-lib.sh"
: "${LAND_POLL:=20}" "${LAND_GATE:=bash nonos-ci/ci-local.sh}" "${LAND_MODE:=main}" "${LAND_TRIES:=6}"
id="$(head -c 6 /dev/urandom | od -An -tx1 | tr -d ' \n')"
ticket="" ticket_sha="" lock_sha=""
log="$(mktemp "${TMPDIR:-/tmp}/land-XXXXXX.log")"

say() { echo "land: $*"; }
cleanup() {
    [ -n "$ticket_sha" ] && cas "$ticket" "$ticket_sha" "" && ticket_sha=""
    [ -n "$lock_sha" ] && cas "$LOCK" "$lock_sha" "" && say "released the lock" && lock_sha=""
}
trap cleanup EXIT
trap 'exit 130' INT TERM HUP

# What lands is what the image is built from, so the gate runs every step.
gate() {
    if NONOS_GATE_FULL=1 $LAND_GATE >>"$log" 2>&1; then return 0; fi
    tail -n 30 "$log"
    say "the gate failed (whole log: $log)"
    return 1
}
# fast_forward BASE: HEAD descends from BASE, the main it was gated on, so
# the push can only move main forward; else it is refused here.
fast_forward() {
    git merge-base --is-ancestor "$1" HEAD && return 0
    say "HEAD does not descend from main $(git rev-parse --short "$1"): refused, nothing pushed"
    exit 1
}
sync_main() {
    git fetch -q "$LAND_REMOTE" "$LAND_MAIN" &&
        git rebase -q "$LAND_REMOTE/$LAND_MAIN" || { say "rebase onto main failed"; exit 1; }
}

# 1. Pre-gate.
sync_main
base="$(git rev-parse "$LAND_REMOTE/$LAND_MAIN")"
say "pre-gate on $(git rev-parse --short "$base")"
gate || exit 1

if [ "$LAND_MODE" = lock ]; then
    # shellcheck source=nonos-ci/land-lock.sh
    . "$here/land-lock.sh"
fi

# Main mode: a plain push, a fast-forward of the gated main or nothing; a
# moved main is fetched, rebased onto and gated again before the next try.
for try in $(seq "$LAND_TRIES"); do
    if fast_forward "$base" && git push -q "$LAND_REMOTE" "HEAD:refs/heads/$LAND_MAIN"; then
        say "landed $(git rev-parse --short HEAD)"
        exit 0
    fi
    [ "$try" -lt "$LAND_TRIES" ] || break
    sync_main
    base="$(git rev-parse "$LAND_REMOTE/$LAND_MAIN")"
    say "main moved: gate again on $(git rev-parse --short "$base") (try $((try + 1)))"
    gate || exit 1
done
say "main kept moving: $LAND_TRIES pushes refused, nothing was overwritten"
exit 1
