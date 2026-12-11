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

# The WebAssembly core spec tests booted (release row O-R7): a development
# image whose kernel starts spawn_proof (nonos-capsule-spawn-proof), with
# wasm, this driver and the suite in its store ([store] wasm_spec), which
# spawn_proof starts after its own checks. Booted under QEMU until the
# the DONE line of the driver; the serial log is the result.
#
#   userland/capsule_wasm_spec/run.sh [LINUX_LOG]
#
# The image leaves out the Linux tools and the films, so the store has room
# for the suite; nonos.toml is put back as it was after. BOOT_TIMEOUT
# (seconds, default 3600) bounds the boot, QEMU_MEM (default 4G) its memory.
# Output: target/wasm-spec/spec-test.log, the lines of the driver from the serial
# log; with LINUX_LOG, a spec-test.log of the driver of wasm3 on Linux
# (userland/nonos_wasm/spec/run.sh), the two held together by assertion.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
LINUX_LOG="${1:+$(cd "$(dirname "$1")" && pwd)/$(basename "$1")}"
OUT="$ROOT/target/wasm-spec"
mkdir -p "$OUT"
saved="$(mktemp)"
cp nonos.toml "$saved"
restore() { cp "$saved" nonos.toml; rm -f "$saved"; }
# nonos.toml is put back on every way out, as userland/capsule_std_tests/run.sh
# puts it back.
trap restore EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

python3 - <<'PY'
import re
s = open("nonos.toml").read()
def setkey(section, key, value, s):
    sec = re.search(r"(?ms)^\[%s\]\n(.*?)(?=^\[|\Z)" % re.escape(section), s)
    if sec is None:
        return s + "\n[%s]\n%s = %s\n" % (section, key, value)
    body = sec.group(1)
    line = re.compile(r"(?m)^%s\s*=.*$" % re.escape(key))
    body = line.sub("%s = %s" % (key, value), body, 1) if line.search(body) else body + "%s = %s\n" % (key, value)
    return s[:sec.start(1)] + body + s[sec.end(1):]
for key, value in (("linux", "false"), ("media", "false"), ("wasm_spec", "true")):
    s = setkey("store", key, value, s)
open("nonos.toml", "w").write(s)
PY

echo "run.sh: building the image"
python3 tools/nonos-dev-image --profile dev --offline --with-feature nonos-capsule-spawn-proof \
	--with-feature nonos-capsule-wasm > "$OUT/image.log" 2>&1 || { tail -n 20 "$OUT/image.log" >&2; exit 1; }
echo "run.sh: booting"
nix run .#qemu -- --image target/dev/tree/target/release/dev/nonos.img --fresh --headless --smp 4 \
	--mem "${QEMU_MEM:-4G}" --timeout "${BOOT_TIMEOUT:-3600}" --expect "NONOS wasm spec DONE" \
	--serial "$OUT/serial.log" > "$OUT/qemu.log" 2>&1 ||
	echo "run.sh: the boot ended without the driver's DONE line" >&2
tr -d '\r' < "$OUT/serial.log" | sed -n 's/^wasm-spec: //p' > "$OUT/spec-test.log"
grep -a "NONOS wasm spec DONE" "$OUT/serial.log" || { echo "run.sh: no DONE line; see $OUT/serial.log" >&2; exit 1; }
if [ -n "$LINUX_LOG" ]; then
	(cd tools && python3 -m nonos_wasm_spec compare "$LINUX_LOG" "$OUT/spec-test.log")
fi
