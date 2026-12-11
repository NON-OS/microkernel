#!/usr/bin/env bash
# libuv for NONOS, checked on the build machine with its own test runner:
#   userland/nonos_node/test/run.sh [nonos_node-out [arch]]
# arch is x86_64 (the default, target/nonos_node) or aarch64
# (target/nonos_node-aarch64); build-libuv.sh made the directory. The test
# runner of the libuv release (test/run-tests, tools/nonos_node pins it) is
# built for NONOS with nonos-cc and checked by check-elf.sh: a static PIE
# with only relative relocations, whose every trap is in a function of the
# NONOS C library. For x86_64 the same sources are then built with the
# probe C library (probe-libc.sh) and every test is run on this host, one
# process per test part as the upstream runner starts them, each call
# answered as the NONOS C library answers its number. OUT/uv-probe.record
# gets each test that did not pass and each call refused or left
# unanswered, and has to be the record kept here (uv-probe-BACKEND.record):
# a run that differs fails. A test whose result goes by scheduling is named
# in uv-probe-BACKEND.varies; it is run and not judged. The run is a prediction: the host answers the
# forwarded calls, and nothing here ran on NONOS. PROBE_ASSUME names calls
# to take as answered (probe-libc.sh), for what a C library that gained
# them would change; that record is uv-probe-BACKEND-assumed.record.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_node test: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_node$SUFFIX}" && pwd)"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
fail() { echo "nonos_node test: $*" >&2; exit 1; }
[ -f "$OUT/libuv.a" ] || fail "no $OUT/libuv.a: run build-libuv.sh first"
BACKEND="$(cat "$OUT/backend")"
UVT="$(cd "$ROOT/tools" && python3 -m nonos_node libuv "$ROOT/target/node-src" \
	--cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"
WORK="$OUT/test"
rm -rf "$WORK"
mkdir -p "$WORK/nonos" "$WORK/host" "$WORK/cwd/test" "$WORK/logs"
SOURCES="$(cd "$UVT/test" && ls ./*.c | grep -v -e benchmark -e runner-win | sed 's|^\./||; s|\.c$||')"

# build CC LIBUV DIR: run-tests in DIR from the tests of the release. pty.h
# is named for test-tty.c, which includes it only where it sees __linux__.
build() {
	# shellcheck disable=SC2086,SC2046
	printf '%s\n' $SOURCES | nice -n 10 xargs -P "${JOBS:-2}" -I{} "$1" -c $(cat "$OUT/cflags") \
		-D_GNU_SOURCE -include pty.h -O1 -w "$UVT/test/{}.c" -o "$3/{}.o" 2> "$3/build.log" ||
		{ tail -30 "$3/build.log" >&2; fail "the test runner does not build with $1"; }
	"$1" "$3"/*.o "$2" -o "$3/run-tests" 2>> "$3/build.log" ||
		{ tail -30 "$3/build.log" >&2; fail "the test runner does not link with $1"; }
}

# The checks first (self.sh): a check that refuses nothing proves nothing.
PROBE=""
if [ "$ARCH" = x86_64 ]; then
	PROBE="$OUT/probe"
	bash "$HERE/probe-libc.sh" "$MUSL" "$PROBE" > /dev/null
fi
self="$(bash "$HERE/self.sh" "$MUSL" "$ARCH" "$WORK/self" "$PROBE") self checks hold"
build "$MUSL/nonos-cc" "$OUT/libuv.a" "$WORK/nonos"
nonos="NONOS static PIE, $(bash "$HERE/check-elf.sh" "$WORK/nonos/run-tests" "$MUSL" "$ARCH") functions trap, all in the C library"
if [ "$ARCH" != x86_64 ]; then
	echo "nonos_node test $ARCH ($BACKEND loop): $self; $nonos; probe not run: nothing here runs an $ARCH program"
	exit 0
fi

# The same sources on the probe C library, and every test run on this host.
UV_BACKEND="$BACKEND" UV_CC="$PROBE/probe-cc" NONOS_MUSL="$MUSL" bash "$HERE/../build-libuv.sh" "$WORK/uv" > /dev/null
build "$PROBE/probe-cc" "$WORK/uv/libuv.a" "$WORK/host"
cp -R "$UVT/test/fixtures" "$WORK/cwd/test/fixtures"
varies="$HERE/uv-probe-$BACKEND.varies"
[ -f "$varies" ] || varies=/dev/null
bash "$HERE/run-probe.sh" "$WORK/host/run-tests" "$WORK/cwd" "$PROBE/sysroot/include/bits/syscall.h" \
	"$WORK/logs" "$varies" > "$OUT/uv-probe.record" 2> "$WORK/run-probe.err" ||
	{ tail -5 "$WORK/run-probe.err" >&2; fail "the probe run did not finish"; }
kept="$HERE/uv-probe-$BACKEND${PROBE_ASSUME:+-assumed}.record"
diff -u "$kept" "$OUT/uv-probe.record" > "$WORK/record.diff" 2>&1 ||
	{ head -40 "$WORK/record.diff" >&2; fail "the probe run is not as recorded in $kept ($WORK/record.diff)"; }
echo "nonos_node test $ARCH ($BACKEND loop): $self; $nonos; probe: $(head -1 "$OUT/uv-probe.record"), as recorded"
