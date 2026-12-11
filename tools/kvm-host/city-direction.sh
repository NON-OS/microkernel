#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# One City art direction, booted and shot for comparison, run on the KVM build
# host from a clean checkout of the repository:
#
#     tools/kvm-host/city-direction.sh <commit> <neon-noir|phosphor|glacier>
#
# Builds the development image of the city profile, boots it under KVM at
# 1920x1080 and again at 3840x2160, opens the City over its recorded log,
# chooses the direction (nonos_toolkit design::city_theme), and takes three
# judged screendumps each time: the overview in the model look, the overview
# in the neon look and a street-level frame, with the spread of the City
# last 60 paints beside each. Results go to
# $NONOS_GATE_RESULTS/<commit>/direction-<name>/ (default ~/gate-results):
# the PNGs, a JSON and serial log per size, and index.md with the commit,
# the sha256 of the image, the machine and the commands. The exit status is 0
# only when both boots shot all three and every shot shows a picture.

set -uo pipefail

commit="${1:?usage: tools/kvm-host/city-direction.sh <commit> <neon-noir|phosphor|glacier>}"
name="${2:?usage: tools/kvm-host/city-direction.sh <commit> <neon-noir|phosphor|glacier>}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
smp="${NONOS_GATE_SMP:-4}"
warm="${NONOS_DIRECTION_WARM:-15}"

if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
    echo "city-direction: the checkout has local changes; run from a clean checkout" >&2
    exit 2
fi
git fetch --quiet origin || { echo "city-direction: git fetch failed" >&2; exit 2; }
git checkout --quiet --detach "$commit" || { echo "city-direction: no commit $commit" >&2; exit 2; }
full="$(git rev-parse HEAD)"
short="$(git rev-parse --short=10 HEAD)"
out="${NONOS_GATE_RESULTS:-$HOME/gate-results}/$short/direction-$name"
mkdir -p "$out"

image=target/dev/tree/target/release/city-dev/nonos.img
build="make dev-image PROFILE=city"
$build > "$out/image.log" 2>&1 || { echo "city-direction: image failed, see $out/image.log" >&2; exit 1; }
sha="$(sha256sum "$image" | cut -d' ' -f1)"

failed=0
{
    echo "# City direction: $name"
    echo
    echo "- commit: \`$full\`"
    echo "- image sha256: \`$sha\`"
    echo "- machine: \`$(uname -n) $(uname -r), $(nproc) CPUs, smp $smp, KVM\`"
    echo "- image command: \`$build\`"
} > "$out/index.md"
for size in 1920x1080 3840x2160; do
    cmd=(tools/nonos-city-gate --direction "$name" --smp "$smp" --size "$size" --warm "$warm"
         --image "$image" --out "$out")
    echo "- $size: \`${cmd[*]}\`" >> "$out/index.md"
    if "${cmd[@]}" > "$out/direction-$size.log" 2>&1; then
        grep '\[DIRECTION\]' "$out/direction-$size.log" | sed 's/^/  - /' >> "$out/index.md"
    else
        failed=1
        echo "  - FAILED: $(tail -n 1 "$out/direction-$size.log")" >> "$out/index.md"
    fi
    grep '\[DIRECTION\]\|\[CITY-PATH\]\|nonos-city-gate:' "$out/direction-$size.log"
done
for png in "$out"/*.png; do
    [ -e "$png" ] && echo "- [$(basename "$png")]($(basename "$png"))" >> "$out/index.md"
done
echo "city-direction: results in $out"
exit "$failed"
