#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The release gate for one commit, run on the KVM build host from a clean
# checkout of the repository:
#
#     tools/kvm-host/gate.sh <commit>
#
# Steps, in order, each with its own log:
#   static     nonos-ci/run-static-checks.sh, whole
#   image      make dev-image (the development image of the qemu profile)
#   selftest   make selftest: the capsule, attest and linux lanes, their logs
#              and report kept under selftest/
#   city       the development image of the city profile, booted under KVM to the
#              City, with screendumps at 1920x1080 and 3840x2160
#
# A step that fails does not stop the independent steps after it; the city
# boot needs only its own image. Results go to $NONOS_GATE_RESULTS/<commit>/
# (default ~/gate-results): one log per step, the screendumps, the sha256 of
# every image built, and summary.txt with one line per step. The exit status
# is 0 only when every step passed.
#
# The run stops before it starts, and between steps, when the file system
# holding the checkout has less than NONOS_GATE_MIN_FREE_GB (70) free.

set -uo pipefail

commit="${1:?usage: tools/kvm-host/gate.sh <commit>}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"

min_free_gb="${NONOS_GATE_MIN_FREE_GB:-70}"
smp="${NONOS_GATE_SMP:-4}"

free_gb() { df -P -BG . | awk 'NR == 2 { sub("G", "", $4); print $4 }'; }
need_disk() {
    local f
    f="$(free_gb)"
    if [ "$f" -lt "$min_free_gb" ]; then
        echo "gate: ${f}G free, below ${min_free_gb}G; stopping" >&2
        exit 2
    fi
}

if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
    echo "gate: the checkout has local changes; run from a clean checkout" >&2
    exit 2
fi
need_disk
git fetch --quiet origin || { echo "gate: git fetch failed" >&2; exit 2; }
git checkout --quiet --detach "$commit" || { echo "gate: no commit $commit" >&2; exit 2; }
full="$(git rev-parse HEAD)"
short="$(git rev-parse --short=10 HEAD)"

out="${NONOS_GATE_RESULTS:-$HOME/gate-results}/$short"
mkdir -p "$out"
summary="$out/summary.txt"
{
    echo "commit $full"
    echo "host $(uname -n) $(uname -r)"
    echo "started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
} > "$summary"

failed=0
# step NAME COMMAND...: runs COMMAND with its output in NAME.log and records
# passed or failed with the elapsed seconds.
step() {
    local name="$1" t0 rc
    shift
    need_disk
    t0="$(date +%s)"
    "$@" > "$out/$name.log" 2>&1
    rc=$?
    if [ "$rc" -eq 0 ]; then
        echo "$name passed $(( $(date +%s) - t0 ))s" >> "$summary"
    else
        echo "$name failed (exit $rc) $(( $(date +%s) - t0 ))s, see $name.log" >> "$summary"
        failed=1
    fi
    return "$rc"
}

# image_sum PATH LABEL: the sha256 of the image into the summary and sha256.txt.
image_sum() {
    if [ -f "$1" ]; then
        (cd "$(dirname "$1")" && sha256sum "$(basename "$1")") | \
            sed "s|  .*|  $2|" >> "$out/sha256.txt"
        echo "image $2 $(cut -d' ' -f1 < <(sha256sum "$1"))" >> "$summary"
    fi
}

# Each shot is judged as it is taken (nonos_city_gate/shots.py, judge): a
# frame that is one colour over 98% of it, or that cannot be read, ends the
# gate with exit 1, so a black City fails this step instead of passing on
# its frame-time readings.
city_shots() {
    local size
    for size in 1920x1080 3840x2160; do
        tools/nonos-city-gate --shots --smp "$smp" --size "$size" \
            --out "$out/city-$size.json" || return 1
    done
}

step static nonos-ci/run-static-checks.sh
step image make dev-image && \
    image_sum target/dev/tree/target/release/qemu-dev/nonos.img qemu-dev
# The lane logs and the report of the suite are kept beside the step log, so
# the run that recorded S2 can be judged again; none is left from a run before.
rm -rf target/selftest
step selftest make selftest
[ -d target/selftest ] && cp -R target/selftest "$out/selftest"
if step city-image make dev-image PROFILE=city; then
    image_sum target/dev/tree/target/release/city-dev/nonos.img city-dev
    step city city_shots
else
    echo "city skipped: no city image" >> "$summary"
    failed=1
fi

echo "finished $(date -u +%Y-%m-%dT%H:%M:%SZ)" >> "$summary"
cat "$summary"
exit "$failed"
