#!/usr/bin/env bash
# The Erlang toolchain of native.sh, checked on the build machine:
#   userland/nonos_erlang/test/native.sh [out-dir]
# x86_64 alone, as it runs here. The NONOS erl is checked by native.sh
# itself; this links native/erl.c the same way in the emulator tree of the
# Erlang of host.sh (HOST, default target/erlang-host), over the stock musl,
# and runs it with ERL_ROOT the layout of OUT/toolchain alone:
#   - with no ERL_ROOT, or a relative one, it is refused with status 2;
#   - it compiles a module with compile:file, and runs it from -pa;
#   - it evaluates an expression and halts with the status asked for.
# Nothing here runs a NONOS program.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_erlang}" && pwd)"
T="$OUT/toolchain"
fail() { echo "nonos_erlang native test: $*" >&2; exit 1; }
[ -f "$T/sizes.txt" ] || fail "no $T: run native.sh first"
HB="$(bash "$HERE/../host.sh" "${HOST:-$ROOT/target/erlang-host}")"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
TARGET="$(uname -m)-pc-linux-musl"
make -C "$HB/erts/emulator" -f "$TARGET/Makefile" -f "$HERE/../native/erl.mk" TYPE=opt FLAVOR=emu \
	TARGET="$TARGET" ERL_TOP="$HB" ERL_NATIVE_DIR="$WORK" "$WORK/erl" > "$WORK/make.log" 2>&1 ||
	{ tail -n 30 "$WORK/make.log" >&2; fail "erl did not link for this host"; }
erl="$WORK/erl"

for root in "" "relative/root"; do
	status=0
	ERL_ROOT="$root" "$erl" -noshell 2> "$WORK/refused.log" || status=$?
	[ "$status" = 2 ] && grep -q "ERL_ROOT must name" "$WORK/refused.log" ||
		fail "ERL_ROOT '$root' not refused (status $status)"
done

export ERL_ROOT="$T"
mkdir -p "$WORK/app"
printf '%s\n' '-module(hello).' '-export([main/0]).' \
	'main() -> io:format("hello from Erlang ~s: ~p~n", [erlang:system_info(otp_release), lists:sum(lists:seq(1, 100))]).' \
	> "$WORK/app/hello.erl"
(cd "$WORK/app" && timeout 120 "$erl" -noshell -eval '{ok, hello} = compile:file("hello")' -s init stop) ||
	fail "hello.erl did not compile"
[ -f "$WORK/app/hello.beam" ] || fail "no hello.beam written"
out="$(cd "$WORK/app" && timeout 120 "$erl" -noshell -pa . -s hello main -s init stop)" || fail "hello did not run"
[ "$out" = "hello from Erlang 28: 5050" ] || fail "hello printed: $out"
status=0
timeout 120 "$erl" -noshell -eval 'erlang:halt(lists:max([3, 7, 5]))' || status=$?
[ "$status" = 7 ] || fail "the evaluated halt ended with $status, not 7"
echo "nonos_erlang native test: no or relative ERL_ROOT refused; hello.erl compiled and run;" \
	"halt status kept; $(tr '\n' ';' < "$T/sizes.txt")"
