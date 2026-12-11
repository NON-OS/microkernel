#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The City showcase for one commit, run on the KVM build host from a clean
# checkout of the repository:
#
#     tools/kvm-host/city-showcase.sh <commit> [--frame-trace]
#
# Builds the development image of the city profile, boots it under KVM at
# 1920x1080 and again at 3840x2160, and takes one screendump of each screen
# in tools/nonos_city_gate/showcase.py: the desktop and dock, the Terminal,
# Files, the Browser, Settings, Processes, the Wallet, the City, its Agora
# and its receipt panel. Each shot is judged non-uniform. Results go to
# $NONOS_GATE_RESULTS/<commit>/showcase/ (default ~/gate-results): the PNGs,
# a JSON and serial log per size, and index.md with the commit, the image
# sha256, the machine and the commands, one row per shot with its mean frame
# time. With --frame-trace (off by default) the frame trace of the compositor is
# on through each boot and the frames that showed input are kept beside
# index.md as ftrace-input-<size>.txt, with their spread in each JSON.
# --apps=LIST shoots those apps (tools/nonos_city_gate/showcase_apps.py)
# instead of the usual screens, and --text-size=largest sets the text size
# in Settings first, its results under showcase-largest. The exit status is 0 only when the image built, both boots reached every
# screen and every shot shows a picture.

set -uo pipefail

usage="usage: tools/kvm-host/city-showcase.sh <commit> [--frame-trace] [--apps=LIST] [--text-size=default|largest]"
commit="${1:?$usage}"
shift
trace=()
size_set=default
for opt in "$@"; do
    case "$opt" in
        --frame-trace) trace+=(--frame-trace) ;;
        --apps=?*) trace+=(--apps "${opt#--apps=}") ;;
        --text-size=default|--text-size=largest) size_set="${opt#--text-size=}"; trace+=(--text-size "$size_set") ;;
        *) echo "city-showcase: unknown option ${opt}; $usage" >&2; exit 2 ;;
    esac
done
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
smp="${NONOS_GATE_SMP:-4}"
warm="${NONOS_SHOWCASE_WARM:-20}"
window="${NONOS_SHOWCASE_WINDOW:-10}"

if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
    echo "city-showcase: the checkout has local changes; run from a clean checkout" >&2
    exit 2
fi
git fetch --quiet origin || { echo "city-showcase: git fetch failed" >&2; exit 2; }
git checkout --quiet --detach "$commit" || { echo "city-showcase: no commit $commit" >&2; exit 2; }
full="$(git rev-parse HEAD)"
short="$(git rev-parse --short=10 HEAD)"
suffix=""
[ "$size_set" = default ] || suffix="-$size_set"
out="${NONOS_GATE_RESULTS:-$HOME/gate-results}/$short/showcase$suffix"
mkdir -p "$out"

# The configuration first, on the host, in under a minute: a store over its
# bound, a stale seal or a lane missing capsule stops here, not hours in.
tools/nonos-preflight --profile city-dev > "$out/preflight.log" 2>&1 ||
    { echo "city-showcase: preflight failed, see $out/preflight.log" >&2; cat "$out/preflight.log" >&2; exit 1; }
image=target/dev/tree/target/release/city-dev/nonos.img
build="make dev-image PROFILE=city"
$build > "$out/image.log" 2>&1 || { echo "city-showcase: image failed, see $out/image.log" >&2; exit 1; }
sha="$(sha256sum "$image" | cut -d' ' -f1)"

failed=0
commands=()
for size in 1920x1080 3840x2160; do
    cmd=(tools/nonos-city-gate --showcase --smp "$smp" --size "$size" --warm "$warm"
         --window "$window" --image "$image" --out "$out" "${trace[@]}")
    commands+=("${cmd[*]}")
    "${cmd[@]}" > "$out/showcase-$size.log" 2>&1 || failed=1
    grep '\[SHOWCASE\]\|\[CITY-PATH\]' "$out/showcase-$size.log"
done

NONOS_SHOWCASE_HEAD="$(printf '%s\n' "commit=$full" "image sha256=$sha" \
    "machine=$(uname -n) $(uname -r), $(nproc) CPUs, smp $smp, KVM" \
    "image command=$build" "${commands[@]/#/showcase command=}")" \
python3 - "$out" <<'PY' || failed=1
import os, sys
sys.path.insert(0, "tools")
from nonos_city_gate.showcase_lines import write_index
head = [line.split("=", 1) for line in os.environ["NONOS_SHOWCASE_HEAD"].splitlines()]
bad = write_index(sys.argv[1], head)
print(f"city-showcase: index.md written, {bad} shots failed their judge")
sys.exit(1 if bad else 0)
PY
echo "city-showcase: results in $out"
exit "$failed"
