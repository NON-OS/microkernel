#!/usr/bin/env bash
# The runtime checked on this host: build.sh with NONOS_CC=cc builds the
# same program, sources and WASI layer the device runs, for this machine,
# and two WASI programs built by rustc for wasm32-wasip1 run under it:
# test/wasi_check.rs checks each part of the layer and that nothing reaches
# past the preopened directory, test/exit_code.rs that an exit code is
# handed on. The run of the device is the gate of the booted image.
#   userland/nonos_wasm/test.sh [work-dir]
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
WORK="${1:-$(mktemp -d)}"
mkdir -p "$WORK"
WORK="$(cd "$WORK" && pwd)"
rustup target list --installed 2>/dev/null | grep -qx wasm32-wasip1 ||
	{ echo "test.sh: needs rustup target add wasm32-wasip1" >&2; exit 1; }

NONOS_CC=cc bash "$HERE/build.sh" "$WORK/host" > /dev/null
WASM="$WORK/host/bin/wasm"
for t in wasi_check exit_code; do
	rustc --edition 2021 -O --target wasm32-wasip1 "$HERE/test/$t.rs" -o "$WORK/$t.wasm"
done

rm -rf "$WORK/run" && mkdir -p "$WORK/run/work"
echo outside > "$WORK/run/outside.txt"
(cd "$WORK/run" && HOST_ONLY=1 "$WASM" --dir work::/work --env GIVEN=yes "$WORK/wasi_check.wasm" one two) |
	tee "$WORK/checks.txt"
[ "$(grep -c '^ok ' "$WORK/checks.txt")" -eq 13 ] || { echo "test.sh: not every check held" >&2; exit 1; }
[ "$(cat "$WORK/run/outside.txt")" = outside ] || { echo "test.sh: a file outside was touched" >&2; exit 1; }

set +e
"$WASM" "$WORK/exit_code.wasm" 3; code=$?
"$WASM" --dir "$WORK/no-such-dir" "$WORK/exit_code.wasm" 0 2> /dev/null; missing=$?
"$WASM" --env NOEQUALS "$WORK/exit_code.wasm" 0 2> /dev/null; badenv=$?
set -e
[ "$code" -eq 3 ] || { echo "test.sh: exit code $code, not 3" >&2; exit 1; }
[ "$missing" -ne 0 ] && [ "$badenv" -ne 0 ] || { echo "test.sh: a bad --dir or --env was taken" >&2; exit 1; }
# A table of no entries and one empty element segment, the module
# binary-leb128.5.wasm of the spec suite.
printf '\0asm\1\0\0\0\4\4\1\x70\0\0\x09\6\1\0\x41\0\x0b\0' > "$WORK/empty-elem.wasm"
printf ':load %s\n' "$WORK/empty-elem.wasm" | "$WASM" --repl 2>&1 | grep Error &&
	{ echo "test.sh: an empty element segment was refused" >&2; exit 1; }
echo "nonos_wasm: 13 checks, the exit code, both refusals and an empty segment held"
