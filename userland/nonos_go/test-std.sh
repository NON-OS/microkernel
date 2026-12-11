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

# Run the tests of the Go standard library on NONOS: for each batch K of N, a
# development image (tools/nonos-dev-image, throwaway keys) whose go_tests
# capsule runs the test binaries of the batch, booted under QEMU until the
# GOTEST-DONE marker, its serial log kept. Report the batches run by
# this invocation, and fail if any boot misses the marker.
#
#   userland/nonos_go/test-std.sh [K...]     (default: every batch)
#
# The tests make as many batches as their size needs, each what one image
# store can carry (gotests.py count).
# Each image leaves out the Linux tools and the films (the store entries
# and the memory of the file service go to the tests) and carries the
# nonos-capsule-go-tests feature; nonos.toml is put back as it was after.
# BOOT_TIMEOUT (seconds, default 21600) bounds the boot of a batch, and
# QEMU_MEM (default 6G) its memory. Each run keeps its logs and report in
# a new directory under target/go-tests.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
tests="$(nix build .#go-std-tests --no-link --print-out-paths)"
N="$(python3 -I userland/nonos_go/gotests.py count "$tests/index.json")"
BATCHES=("$@")
if [ ${#BATCHES[@]} -eq 0 ]; then
	BATCHES=($(seq 1 "$N"))
fi
mkdir -p "$ROOT/target/go-tests"
OUT="$(mktemp -d "$ROOT/target/go-tests/run.XXXXXX")"
echo "test-std.sh: evidence directory $OUT"

saved="$(mktemp)"
cp nonos.toml "$saved"
restore() { cp "$saved" nonos.toml; rm -f "$saved"; }
trap restore EXIT

serial_logs=()
boot_failed=0
for K in "${BATCHES[@]}"; do
	cases="$(python3 -I userland/nonos_go/gotests.py batch "$tests/index.json" "$K/$N")"
	expected="$(printf '%s\n' "$cases" | awk 'END { print NR }')"
	batch_dir="$(mktemp -d "$OUT/batch-$K.XXXXXX")"
	cp "$saved" nonos.toml
	python3 - "$K/$N" <<'EOF'
import re, sys
spec = sys.argv[1]
s = open("nonos.toml").read()
def setkey(section, key, value, s):
    sec = re.search(r"(?ms)^\[%s\]\n(.*?)(?=^\[|\Z)" % re.escape(section), s)
    if sec is None:
        return s + "\n[%s]\n%s = %s\n" % (section, key, value)
    body = sec.group(1)
    line = re.compile(r"(?m)^%s\s*=.*$" % re.escape(key))
    body = line.sub("%s = %s" % (key, value), body, 1) if line.search(body) else body + "%s = %s\n" % (key, value)
    return s[:sec.start(1)] + body + s[sec.end(1):]
feat = re.search(r"(?m)^features\s*=\s*\[(.*)\]\s*$", s)
if feat is None:
    sys.exit("test-std.sh: nonos.toml has no features line")
items = [x.strip() for x in feat.group(1).split(",") if x.strip()]
if '"nonos-capsule-go-tests"' not in items:
    items.append('"nonos-capsule-go-tests"')
s = s[:feat.start(1)] + ", ".join(items) + s[feat.end(1):]
s = setkey("store", "linux", "false", s)
s = setkey("store", "media", "false", s)
s = setkey("store", "go_tests", '"%s"' % spec, s)
open("nonos.toml", "w").write(s)
EOF
	echo "test-std.sh: batch $K/$N: building the image"
	python3 tools/nonos-dev-image --profile dev --offline > "$batch_dir/image.log" 2>&1 || {
		echo "test-std.sh: batch $K/$N: the image did not build; see $batch_dir/image.log" >&2
		tail -n 20 "$batch_dir/image.log" >&2
		exit 1
	}
	echo "test-std.sh: batch $K/$N: booting"
	serial="$batch_dir/boot.serial"
	serial_logs+=("$serial")
	if ! nix run .#qemu -- --image target/dev/tree/target/release/dev/nonos.img --fresh --headless --smp 4 \
		--mem "${QEMU_MEM:-6G}" --timeout "${BOOT_TIMEOUT:-21600}" --expect "(?m)GOTEST-DONE packages=$expected\r?$" \
		--serial "$serial" > "$batch_dir/qemu.log" 2>&1 ||
		! python3 -I - "$serial" "$expected" <<'PYTHON'
import sys

with open(sys.argv[1], encoding="utf-8", errors="replace") as log:
    seen = any(line.partition("GOTEST")[2].strip() == f"-DONE packages={sys.argv[2]}" for line in log)
raise SystemExit(not seen)
PYTHON
	then
		boot_failed=1
		echo "test-std.sh: batch $K/$N: the boot did not complete the expected $expected packages" >&2
	fi
	if [ ! -f "$serial" ]; then
		: > "$serial"
	fi
done

python3 -I userland/nonos_go/gotests.py report "${serial_logs[@]}" --json "$OUT/report.json" \
	--omitted "$tests/omitted.json" | tee "$OUT/report.txt"

# Against Linux (O-R4): GO_LINUX_JSON names `go test -json std` from the same
# toolchain on Linux; the first line of the comparison is the count of the row.
if [ -n "${GO_LINUX_JSON:-}" ]; then
	linux_json="$(realpath "$GO_LINUX_JSON")"
	(cd tools && python3 -m nonos_go_compare "$OUT/report.json" "$linux_json") | tee "$OUT/against-linux.txt"
fi

exit "$boot_failed"
