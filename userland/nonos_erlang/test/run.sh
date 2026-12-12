#!/usr/bin/env bash
# Erlang/OTP for NONOS, checked on the build machine:
#   userland/nonos_erlang/test/run.sh [nonos_erlang-out [arch]]
# arch is x86_64 (the default, target/nonos_erlang) or aarch64
# (target/nonos_erlang-aarch64); build.sh made the directory, and
# suite/build.sh erlang-test in it.
# For either machine: the build is for that machine, with no JIT (the emu
# flavor alone), no socket NIF, no kernel poll and no CPU-time clock, as
# configure.args and config.nonos ask; beam and erlang-test are static
# PIEs with relative relocations alone and every trap in the C library
# (tools/nonos-native-check); and trap.c of userland/nonos_perl/test, which
# traps by itself, is refused as an object and as a program.
# On x86_64 the Erlang of host.sh (HOST, default target/erlang-host), the
# same release and patch over the stock musl, runs refused.erl with fork
# and vfork answered ENOSYS (strace -e inject), as the NONOS C library
# answers them: each start of a program must be refused and the emulator
# must go on; then erlang-test (suite/host.sh), whose records must be
# those of erlang-test.expected. The results are kept in OUT/test. The
# host runs predict a booted run and are no evidence of one; nothing here
# runs a NONOS program.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_erlang test: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_erlang$SUFFIX}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}" && pwd)"
CHECK="$ROOT/tools/nonos-native-check"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_erlang test: $*" >&2; exit 1; }
KEPT="$OUT/test"
rm -rf "$KEPT"
mkdir -p "$KEPT"

# The configuration the build was made with.
B="$OUT/build"
TARGET="$ARCH-unknown-linux-musl"
[ "$(cat "$B/.nonos-arch" 2>/dev/null)" = "$ARCH" ] || fail "$OUT is not a build for $ARCH"
grep -qx 'JIT_ENABLED=no' "$B/erts/emulator/$TARGET/Makefile" || fail "the JIT is enabled"
[ "$(ls "$B/erts/emulator/obj/$TARGET/opt")" = emu ] || fail "a flavor other than emu is built"
for undef in ESOCK_ENABLE ERTS_ENABLE_KERNEL_POLL HAVE_CLOCK_GETTIME_CPU_TIME WORDS_BIGENDIAN; do
	grep -qx "/\* #undef $undef \*/" "$B/erts/$TARGET/config.h" || fail "$undef is defined in config.h"
done

# The NONOS programs, as the loader takes them.
bash "$CHECK" program "$ARCH" "$B/bin/$TARGET/beam.smp" "$MUSL" > "$KEPT/beam.native" || fail "beam is refused"
bash "$CHECK" program "$ARCH" "$OUT/test-suite/erlang-test" "$MUSL" > "$KEPT/erlang-test.native" ||
	fail "erlang-test is refused"
traps="$(sed -n 's/.*, \([0-9]*\) functions trap,.*/\1/p' "$KEPT/erlang-test.native")"
# A program that traps by itself is refused, object and program.
TRAP="$ROOT/userland/nonos_perl/test/trap.c"
"$MUSL/nonos-cc" -c -O2 -o "$WORK/trap.o" "$TRAP"
if bash "$CHECK" objects "$ARCH" "$WORK/trap.o" 2> "$WORK/trap.log"; then fail "the object of trap.c was kept"; fi
grep -q "traps into the kernel itself in: main" "$WORK/trap.log" || fail "trap.o refused for another reason"
"$MUSL/nonos-cc" -o "$WORK/trap" "$WORK/trap.o"
if bash "$CHECK" program "$ARCH" "$WORK/trap" "$MUSL" > "$WORK/trap.log" 2>&1; then fail "trap.c was kept as a program"; fi
grep -q "traps into the kernel itself, outside .* in: main" "$WORK/trap.log" || fail "the trap program refused for another reason"
nonos="NONOS beam and erlang-test static PIEs, $traps functions trap, all in the C library; trap.c refused"

if [ "$ARCH" != x86_64 ]; then
	echo "nonos_erlang test $ARCH: host runs not made: nothing here runs an $ARCH program; $nonos"
	exit 0
fi
HB="$(bash "$ROOT/userland/nonos_erlang/host.sh" "${HOST:-$ROOT/target/erlang-host}")"
"$HB/bin/erlc" -o "$WORK" "$HERE/refused.erl" 2> "$KEPT/refused.log" || fail "refused.erl does not compile"
strace -f -qq -o /dev/null -e trace=fork,vfork -e inject=fork,vfork:error=ENOSYS \
	"$HB/bin/erl" -noshell -pa "$WORK" -kernel inetrc "\"$ROOT/userland/nonos_erlang/suite/inetrc\"" \
	-run refused main > "$KEPT/refused" 2>> "$KEPT/refused.log" < /dev/null || fail "refused.erl did not end"
diff "$HERE/refused.expected" "$KEPT/refused" > "$KEPT/refused.diff" ||
	fail "the refusals are not refused.expected: $(head -n 4 "$KEPT/refused.diff" | paste -sd' ')"
bash "$ROOT/userland/nonos_erlang/suite/host.sh" "$HB" > "$KEPT/erlang-test.records" 2> "$KEPT/rounds" ||
	fail "the Linux reference did not end in a summary"
grep '^SUMMARY ' "$KEPT/erlang-test.records" > "$KEPT/summary"
diff "$HERE/erlang-test.expected" "$KEPT/erlang-test.records" > "$KEPT/records.diff" ||
	fail "the records are not erlang-test.expected: $(head -n 4 "$KEPT/records.diff" | paste -sd' ')"
echo "nonos_erlang test x86_64: refusals as refused.expected; $(cat "$KEPT/summary"); $nonos"
