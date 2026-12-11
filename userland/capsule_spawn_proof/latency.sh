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
#
# The booted IPC and syscall gate figures (src/latency): a development image
# with spawn_proof, booted under KVM, its NONOS latency lines kept in
# target/latency/latency.log. Figures under emulation say nothing about the
# kernel, so without /dev/kvm the script stops unless LATENCY_ALLOW_TCG=1.
#
#   userland/capsule_spawn_proof/latency.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
OUT="$ROOT/target/latency"
mkdir -p "$OUT"

if [ ! -w /dev/kvm ] && [ "${LATENCY_ALLOW_TCG:-0}" != 1 ]; then
	echo "latency.sh: no writable /dev/kvm; set LATENCY_ALLOW_TCG=1 to boot under emulation anyway" >&2
	exit 2
fi

echo "latency.sh: building the image"
python3 tools/nonos-dev-image --profile dev --offline --with-feature nonos-capsule-spawn-proof \
	> "$OUT/image.log" 2>&1 || { tail -n 20 "$OUT/image.log" >&2; exit 1; }
echo "latency.sh: booting"
nix run .#qemu -- --image target/dev/tree/target/release/dev/nonos.img --fresh --headless --smp 4 \
	--mem "${QEMU_MEM:-4G}" --timeout "${BOOT_TIMEOUT:-1800}" --expect "NONOS LATENCY DONE" \
	--serial "$OUT/serial.log" > "$OUT/qemu.log" 2>&1 ||
	echo "latency.sh: the boot ended without NONOS LATENCY DONE" >&2
tr -d '\r' < "$OUT/serial.log" | grep -a "^NONOS latency " > "$OUT/latency.log" || true
cat "$OUT/latency.log"
grep -aq "NONOS LATENCY DONE" "$OUT/serial.log" || { echo "latency.sh: see $OUT/serial.log" >&2; exit 1; }
! grep -q ": FAIL" "$OUT/latency.log"
