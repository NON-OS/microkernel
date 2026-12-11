# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The lock mode of the landing lane (LAND_MODE=lock), sourced by land.sh
# after the pre-gate: a ticket in LAND_NS/queue, the lock LAND_NS/lock
# taken at the head of the queue, a second gate when main moved, and the
# push. It needs a remote that takes refs under LAND_NS.

# 2. Ticket.
ticket="$QUEUE/$(printf '%015d' "$(($(now) * 1000 + RANDOM % 1000))")-$id"
ticket_sha="$(object "$base" "owner=$id" "seen=$(now)")"
cas "$ticket" "" "$ticket_sha" || { ticket_sha=""; say "could not take a ticket"; exit 1; }
say "queued as ${ticket##*/}"

# 3. Wait for the head of the queue and a free lane.
waited=0
while :; do
    drop_stale
    first="$(queue | head -n 1 | cut -d' ' -f1)"
    held="$(remote_sha "$LOCK")"
    if [ "$first" = "$ticket" ]; then
        if [ -n "$held" ] && expired "$held"; then
            cas "$LOCK" "$held" "" && say "broke an expired lock"
            held="$(remote_sha "$LOCK")"
        fi
        if [ -z "$held" ]; then
            taken="$(now)"
            sha="$(object "$base" "owner=$id" "taken=$taken" "expires=$((taken + LAND_HOLD))" "base=$base")"
            if cas "$LOCK" "" "$sha"; then
                lock_sha="$sha"
                cas "$ticket" "$ticket_sha" "" && ticket_sha=""
                break
            fi
        fi
    fi
    if [ -n "${LAND_WAIT:-}" ] && [ "$waited" -ge "$LAND_WAIT" ]; then say "gave up waiting"; exit 75; fi
    sleep "$LAND_POLL"
    waited=$((waited + LAND_POLL))
    fresh="$(object "$base" "owner=$id" "seen=$(now)")"
    cas "$ticket" "$ticket_sha" "$fresh" && ticket_sha="$fresh"
done
say "holds the lock"

# 4. Main moved: rebase and gate again, with the one renewal.
if [ "$(remote_sha "refs/heads/$LAND_MAIN")" != "$base" ]; then
    sync_main
    base="$(git rev-parse "$LAND_REMOTE/$LAND_MAIN")"
    renewed="$(object "$base" "owner=$id" "taken=$(field "$lock_sha" taken)" \
        "expires=$(($(field "$lock_sha" expires) + LAND_RENEW))" "base=$base")"
    cas "$LOCK" "$lock_sha" "$renewed" && lock_sha="$renewed"
    say "main moved: gate again on $(git rev-parse --short "$base")"
    gate || exit 1
fi

# 5. Push, only while the lock is still ours: a plain fast-forward of main.
[ "$(remote_sha "$LOCK")" = "$lock_sha" ] || { lock_sha=""; say "the lock expired and was taken"; exit 1; }
fast_forward "$base"
if git push -q "$LAND_REMOTE" "HEAD:refs/heads/$LAND_MAIN"; then
    say "landed $(git rev-parse --short HEAD)"
    exit 0
fi
say "main moved outside the lane; nothing was overwritten"
exit 1
