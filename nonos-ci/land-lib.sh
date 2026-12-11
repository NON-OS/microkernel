# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The landing lane, the parts land.sh is made of (sourced, not run). Every
# change to a lane ref is a compare-and-swap push: the server takes it only
# when the ref still holds what the caller read, so two callers never both
# win. Settings, all optional:
#   LAND_REMOTE  the remote (origin)        LAND_MAIN  the branch (main)
#   LAND_NS      the lane refs (refs/landing)
#   LAND_CLOCK   a file holding the time in epoch seconds, for tests
#   LAND_HOLD    seconds a lock holds (2700) LAND_RENEW  one renewal (900)
#   LAND_SEEN    seconds before a silent ticket is stale (300)

: "${LAND_REMOTE:=origin}" "${LAND_MAIN:=main}" "${LAND_NS:=refs/landing}"
: "${LAND_HOLD:=2700}" "${LAND_RENEW:=900}" "${LAND_SEEN:=300}"
LOCK="$LAND_NS/lock"
QUEUE="$LAND_NS/queue"

now() { if [ -n "${LAND_CLOCK:-}" ]; then cat "$LAND_CLOCK"; else date +%s; fi; }

# remote_sha REF: what the remote holds at REF, empty when absent.
remote_sha() { git ls-remote "$LAND_REMOTE" "$1" | awk -v r="$1" '$2 == r { print $1 }'; }

# cas REF EXPECTED NEW: set REF to NEW (empty NEW deletes it) only while the
# remote holds EXPECTED there (empty EXPECTED: only while it is absent).
cas() {
    [ -n "$2$3" ] || return 1 # deleting what is absent wins nothing
    git push -q --force-with-lease="$1:$2" "$LAND_REMOTE" "${3:+$3}:$1" 2>/dev/null
}

# field SHA KEY: one key=value line of a lane object, fetched when needed.
field() {
    git cat-file -e "$1" 2>/dev/null || git fetch -q "$LAND_REMOTE" "$1" 2>/dev/null ||
        git fetch -q "$LAND_REMOTE" "+$LAND_NS/*:refs/landing-seen/*" 2>/dev/null
    git log -1 --format=%B "$1" 2>/dev/null | sed -n "s/^$2=//p" | head -n 1
}

# object BASE FIELDS...: an empty commit on BASE carrying the fields, one
# per line. Nothing in it is a name: the owner is a random id per landing.
object() {
    local base="$1"
    shift
    git commit-tree "$base^{tree}" -p "$base" -m "landing lane" -m "$(printf '%s\n' "$@")"
}

# queue: the waiting tickets, oldest first, as "ref sha" lines. A ticket is
# named by its arrival time in milliseconds, zero padded, then its id.
queue() {
    git ls-remote "$LAND_REMOTE" "$QUEUE/*" | awk '{ print $2, $1 }' | sort
}

# expired SHA: the lock object SHA is past its expiry.
expired() { [ "$(now)" -ge "$(field "$1" expires)" ]; }

# drop_stale: delete every ticket not refreshed for LAND_SEEN seconds; the
# lease on its own sha keeps a live refresh from being lost.
drop_stale() {
    local ref sha seen
    while read -r ref sha; do
        [ -n "$ref" ] || continue
        seen="$(field "$sha" seen)"
        if [ -z "$seen" ] || [ "$(now)" -ge $((seen + LAND_SEEN)) ]; then
            cas "$ref" "$sha" "" && echo "land: dropped a stale ticket $ref"
        fi
    done < <(queue)
}
