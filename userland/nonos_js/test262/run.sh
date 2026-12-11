#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

# test262 booted (release row O-R6): a development image with the test262
# tool (nonos-capsule-test262), the suite on a packages drive at /pkg
# signed with the throwaway keys of that image (drive.sh), and the Terminal
# typing the run the steps give (cd tools && python3 -m nonos_test262 steps)
# until the Result line of the runner. The same runner, built for Linux, runs
# over the same tree first; the two logs are then compared.
#
#   userland/nonos_js/test262/run.sh
#
# Output in target/test262: linux.log, the Linux run; drive/serial.log, the
# NONOS run; the comparison on stdout.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"
OUT="$ROOT/target/test262"
HERE=userland/nonos_js/test262
mkdir -p "$OUT"

echo "run.sh: the suite and the Linux runner"
CC="${HOST_CC:-cc}" bash "$HERE/build.sh" "$OUT/linux"
(cd "$OUT/linux/drive" && "$OUT/linux/bin/run-test262" -c test262.conf -d test262/test) > "$OUT/linux.log" 2>&1 || true
echo "run.sh: building the image"
python3 tools/nonos-dev-image --profile dev --offline --with-feature nonos-capsule-test262 \
	> "$OUT/image.log" 2>&1 || { tail -n 20 "$OUT/image.log" >&2; exit 1; }
bash "$HERE/drive.sh" "$OUT/linux" "$OUT/pkg.img"
echo "run.sh: booting"
(cd tools && python3 -m nonos_test262 steps) > "$OUT/test262.steps"
tools/nonos-drive --image target/dev/tree/target/release/dev/nonos.img --out "$OUT/drive" \
	--steps "$OUT/test262.steps" --qemu-arg=--package-drive --qemu-arg="$OUT/pkg.img" ||
	echo "run.sh: the drive ended before the Result line" >&2
tr -d '\r' < "$OUT/drive/serial.log" > "$OUT/nonos.log"
(cd tools && python3 -m nonos_test262 compare "$OUT/linux.log" "$OUT/nonos.log")
