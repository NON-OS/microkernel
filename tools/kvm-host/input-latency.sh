#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Input posted to frame flipped for one commit, run on the KVM build host
# from a clean checkout of the repository:
#
#     tools/kvm-host/input-latency.sh <commit>
#
# Builds the development image of the city profile, boots it under KVM at
# 1920x1080 to the desktop, turns the frame trace of the compositor on with its
# chord and moves the pointer (tools/nonos_city_gate/latency.py). Results go
# to $NONOS_GATE_RESULTS/<commit>/latency/ (default ~/gate-results): the
# JSON with the frames read and their p50, p99 and max in milliseconds, the
# [FTRACE] lines and the serial log. This is the software share of input
# to photon; a camera measures the rest. The exit status is 0 only when the
# image built and the boot printed input lines.

set -uo pipefail

commit="${1:?usage: tools/kvm-host/input-latency.sh <commit>}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
smp="${NONOS_GATE_SMP:-4}"

if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
    echo "input-latency: the checkout has local changes; run from a clean checkout" >&2
    exit 2
fi
git fetch --quiet origin || { echo "input-latency: git fetch failed" >&2; exit 2; }
git checkout --quiet --detach "$commit" || { echo "input-latency: no commit $commit" >&2; exit 2; }
short="$(git rev-parse --short=10 HEAD)"
out="${NONOS_GATE_RESULTS:-$HOME/gate-results}/$short/latency"
mkdir -p "$out"

image=target/dev/tree/target/release/city-dev/nonos.img
make dev-image PROFILE=city > "$out/image.log" 2>&1 ||
    { echo "input-latency: image failed, see $out/image.log" >&2; exit 1; }
tools/nonos-city-gate --latency --smp "$smp" --size 1920x1080 --image "$image" \
    --out "$out/latency-1920x1080.json" > "$out/latency.log" 2>&1
status=$?
grep '\[LATENCY\]' "$out/latency.log"
echo "input-latency: results in $out"
exit "$status"
