#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Input posted to frame flipped on one core and 256M, with a radio of the
# host handed to the guest and without, for one commit, run on the KVM build
# host from a clean checkout of the repository:
#
#     NONOS_RADIO_DEVICE='-device usb-host,vendorid=0x8087,productid=0x0026' \
#         tools/kvm-host/radio-latency.sh <commit>
#
# NONOS_RADIO_DEVICE is the QEMU words that give the guest the radio: a USB
# Bluetooth adapter (usb-host) or a Wi-Fi card bound to vfio-pci
# (vfio-pci,host=BB:DD.F). Once a Wi-Fi radio is up its driver scans in the
# background (the iwlwifi sweep, the rtl8821ce scanner), so the second boot
# moves the pointer while a scan runs; a Bluetooth driver looks for its
# controller and serves it. Builds the development image of the city profile,
# then boots it twice at $NONOS_GATE_SMP CPUs (default 1) and $NONOS_GATE_MEM
# (default 256M): once with no radio, once with it, each time with the frame
# trace of the compositor on and the pointer moved (tools/nonos_city_gate/
# latency.py). Results go to $NONOS_GATE_RESULTS/<commit>/radio-latency/
# (default ~/gate-results): per boot the JSON with p50, p99 and max in
# milliseconds and its logs. Run it on the commit before a change and on the
# change to compare them. The trace times pointer moves; keys are not traced.
# The exit status is 0 only when both boots printed input lines, 2 when no
# radio was given (the boot with none still runs) or the checkout is not
# clean, 1 otherwise.

set -uo pipefail

commit="${1:?usage: tools/kvm-host/radio-latency.sh <commit>}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
smp="${NONOS_GATE_SMP:-1}"
mem="${NONOS_GATE_MEM:-256M}"
radio="${NONOS_RADIO_DEVICE:-}"
size="${NONOS_GATE_SIZE:-1280x800}"

if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
    echo "radio-latency: the checkout has local changes; run from a clean checkout" >&2
    exit 2
fi
git fetch --quiet origin || { echo "radio-latency: git fetch failed" >&2; exit 2; }
git checkout --quiet --detach "$commit" || { echo "radio-latency: no commit $commit" >&2; exit 2; }
short="$(git rev-parse --short=10 HEAD)"
out="${NONOS_GATE_RESULTS:-$HOME/gate-results}/$short/radio-latency"
mkdir -p "$out"

image=target/dev/tree/target/release/city-dev/nonos.img
make dev-image PROFILE=city > "$out/image.log" 2>&1 ||
    { echo "radio-latency: image failed, see $out/image.log" >&2; exit 1; }

# One boot: $1 names it, $2 is the QEMU words of the radio (empty: none).
measure() {
    local name="$1" words="$2"
    NONOS_QEMU_EXTRA="$words" tools/nonos-city-gate --latency --smp "$smp" --mem "$mem" \
        --size "$size" --image "$image" --out "$out/$name.json" > "$out/$name.log" 2>&1
    local status=$?
    grep '\[LATENCY\]' "$out/$name.log" | sed "s/^/$name: /"
    return "$status"
}

echo "radio-latency: $short at $smp CPU, $mem"
measure no-radio ""
bare=$?
if [ -z "$radio" ]; then
    echo "radio-latency: NONOS_RADIO_DEVICE is empty: no boot with a radio; results in $out" >&2
    exit 2
fi
measure radio "$radio"
with=$?
echo "radio-latency: results in $out"
[ "$bare" -eq 0 ] && [ "$with" -eq 0 ]
