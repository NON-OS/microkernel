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

# The Rust std suite booted (release row A1): a development image whose
# kernel starts spawn_proof (nonos-capsule-spawn-proof), with the upstream
# std suite in its store ([store] std_tests), which spawn_proof starts with
# --test-threads=1 after its own checks. Booted under QEMU until libtest
# summary; the serial log is the result.
#
#   userland/capsule_std_tests/run.sh
#
# The image leaves out the Linux tools and the films, so the store has room
# for the suite; nonos.toml is put back as it was after. BOOT_TIMEOUT
# (seconds, default 3600) bounds the boot, QEMU_MEM (default 4G) its memory.
# Output: target/std-tests/serial.log, its "test result:" line printed.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
OUT="$ROOT/target/std-tests"
mkdir -p "$OUT"
saved="$(mktemp)"
cp nonos.toml "$saved"
restore() { cp "$saved" nonos.toml; rm -f "$saved"; }
# nonos.toml is put back on every way out: a finished run, a failed build or
# boot (set -e), and an interrupt or the TERM of an outer timeout, each turned
# into an exit so the EXIT trap runs.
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
for key, value in (("linux", "false"), ("media", "false"), ("std_tests", "true")):
    s = setkey("store", key, value, s)
open("nonos.toml", "w").write(s)
PY

echo "run.sh: building the image"
python3 tools/nonos-dev-image --profile dev --offline --with-feature nonos-capsule-spawn-proof \
	> "$OUT/image.log" 2>&1 || { tail -n 20 "$OUT/image.log" >&2; exit 1; }
echo "run.sh: booting"
nix run .#qemu -- --image target/dev/tree/target/release/dev/nonos.img --fresh --headless --smp 4 \
	--mem "${QEMU_MEM:-4G}" --timeout "${BOOT_TIMEOUT:-3600}" --expect "NONOS std tests DONE" \
	--serial "$OUT/serial.log" > "$OUT/qemu.log" 2>&1 ||
	echo "run.sh: the boot ended without the suite's end line" >&2
grep -a "test result:" "$OUT/serial.log" || { echo "run.sh: no test result line; see $OUT/serial.log" >&2; exit 1; }
