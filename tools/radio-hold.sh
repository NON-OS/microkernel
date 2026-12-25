#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# How long a radio scan holds the core, on the host, for each commit given
# (default: origin/main and HEAD), as one job with no machine to boot and no
# radio:
#
#     tools/radio-hold.sh [<commit>...]
#
# Each commit is checked out in a worktree of its own under $TMPDIR and its
# host proofs drive the scan code of the drivers with recorded frames: the
# rtl8821ce drain of a full receive ring and its channel hop, and the
# background scan step of the Wi-Fi core the iwlwifi driver sweeps with
# (rtl8821ce_proofs scanner_tests/hold.rs, nonos_wifi_core_proofs
# privacy/hold_tests.rs). Each prints a [HOLD] line: the p50, p99 and max of
# one step. On one core a key pressed during a scan waits at least that long
# for the scan to give the core back.
#
# The [TURN] line counts the turns the rtl8821ce serve loop takes in a second
# when its receive fails at once: a loop that sleeps takes about ten. A commit
# without that proof has its serve loop read instead, and the line says so.
# The Bluetooth desk wait is not run on the host; its line reads the source
# the same way.
#
# This is the scan's share on the host: no kernel, no compositor and no bus.
# Input to the screen on one core and 256M, booted with a radio of the host,
# is tools/kvm-host/radio-latency.sh. Exit 0 when every commit was measured.

set -uo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
[ "$#" -gt 0 ] || set -- origin/main HEAD
git fetch --quiet origin || echo "radio-hold: git fetch failed; using the commits as they are here" >&2

status=0
for commit in "$@"; do
    short="$(git rev-parse --short=10 "$commit" 2>/dev/null)" ||
        { echo "radio-hold: no commit $commit" >&2; status=1; continue; }
    tree="$(mktemp -d "${TMPDIR:-/tmp}/radio-hold.XXXXXX")"
    git worktree add --quiet --detach "$tree/src" "$short" ||
        { echo "radio-hold: no worktree for $short" >&2; status=1; continue; }
    echo "radio-hold: $short"
    for crate in rtl8821ce_proofs nonos_wifi_core_proofs; do
        lines="$(cd "$tree/src/userland/$crate" &&
            CARGO_TARGET_DIR="$tree/target" cargo test -q --release hold_ -- --nocapture --test-threads=1 2>&1)" ||
            { echo "radio-hold: $short $crate: the proofs failed" >&2; status=1; }
        found="$(printf '%s\n' "$lines" | grep -oE '\[(HOLD|TURN)\].*')"
        [ -n "$found" ] && printf '%s\n' "$found" | sed "s/^/  /" ||
            echo "  $crate: no hold proof in this commit"
    done
    run="$tree/src/userland/capsule_driver_rtl8821ce/src/serve/run.rs"
    if ! grep -q "hold_a_turn_whose_receive_fails_at_once" \
        "$tree/src/userland/rtl8821ce_proofs/src/scanner_tests/hold.rs" 2>/dev/null; then
        if grep -q "recv_ready" "$run"; then
            echo "  [TURN] rtl8821ce serve loop: read from the source, it sleeps on a receive that fails at once"
        else
            echo "  [TURN] rtl8821ce serve loop: read from the source, no sleep on a receive that fails at once: it holds the core"
        fi
    fi
    desk="$tree/src/userland/capsule_driver_bt_usb/src/run/desk.rs"
    if grep -q "RecvTurn::Park" "$desk"; then
        echo "  [TURN] bt_usb desk wait: read from the source, it sleeps out its wait on a receive that fails at once"
    else
        echo "  [TURN] bt_usb desk wait: read from the source, it returns at once on a receive that fails at once: its pauses hold the core"
    fi
    git worktree remove --force "$tree/src"
    rm -rf "$tree"
done
exit "$status"
