#!/usr/bin/env bash
# The std runner (runner.zig), checked on this Linux host over cases.zig:
#   userland/nonos_zig/std/check.sh ZIG ZIG_LIB [STD_OUT SYSROOT]
# ZIG and ZIG_LIB are the pinned Zig and its stock library. With STD_OUT, a
# directory build.sh made for nonos, and the NONOS sysroot, check-built.sh
# keeps cases.zig built with the patched library there and refuses it built
# with the stock one, whose Zig code traps into the kernel itself. The
# leak, the logged error, a test that ends the process resumed as a CRASH,
# the batch stop, the done mark, the summary and the working directory are
# each held. It uses /tmp/zig-std.at, /tmp/zig-std.done and /tmp/zig-std,
# as the runner does on NONOS.
set -euo pipefail
ZIG="$1" LIB="$2"
HERE="$(cd "$(dirname "$0")" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK" /tmp/zig-std.at /tmp/zig-std.done /tmp/zig-std' EXIT
fail() { echo "zig std runner check: $*" >&2; exit 1; }
export ZIG_GLOBAL_CACHE_DIR="$WORK/cache" ZIG_LOCAL_CACHE_DIR="$WORK/cache"
"$ZIG" test --zig-lib-dir "$LIB" -target x86_64-linux-musl -lc -static \
	--test-runner "$HERE/runner.zig" "$HERE/cases.zig" --test-no-exec -femit-bin="$WORK/cases"
has() { grep -qxF "$1" "$WORK/$2" || fail "$2 lacks: $1"; }
rm -f /tmp/zig-std.at /tmp/zig-std.done
# The first run ends inside test 5, before any summary.
if "$WORK/cases" > "$WORK/one" 2>/dev/null; then fail "the run did not end at test 5"; fi
has "PASS cases.test.passes" one
has "SKIP cases.test.skips" one
has "FAIL cases.test.fails (TestUnexpectedResult)" one
has "FAIL cases.test.leaks (leaked memory)" one
has "FAIL cases.test.logs__an_error (an error was logged)" one
has "RUN 5 cases.test.ends_the_process" one
! grep -q SUMMARY "$WORK/one" || fail "a summary before the end"
# The resume names the crash and finishes after it, the counts carried over.
"$WORK/cases" resume > "$WORK/two" 2>/dev/null && fail "a run with failures exited 0"
has "CRASH cases.test.ends_the_process (it ended the process or was stopped)" two
has "PASS cases.test.after_the_end" two
has "PASS cases.test.runs_in_/tmp/zig-std" two
has "PASS cases.test.a_missing_network_is_a_skip_only_for_Io.net" two
has "SUMMARY total 9 pass 4 fail 3 crash 1 timeout 0 skip 1" two
[ -e /tmp/zig-std.done ] || fail "no done mark"
"$WORK/cases" resume > "$WORK/three" 2>/dev/null
has "SUMMARY total 9 pass 4 fail 3 crash 1 timeout 0 skip 1" three
# A mark that keeps no summary says that the run is complete.
: > /tmp/zig-std.done
"$WORK/cases" resume > "$WORK/three-empty" 2>/dev/null
has "SUMMARY already complete in this boot" three-empty
# A batch of 0 s stops after one test, at a test boundary, for the resume.
rm -f /tmp/zig-std.at /tmp/zig-std.done
ZIG_STD_BATCH=0 "$WORK/cases" 6 > "$WORK/four" 2>/dev/null || true
has "PASS cases.test.after_the_end" four
rm -f /tmp/zig-std.at /tmp/zig-std.done
ZIG_STD_BATCH=0 "$WORK/cases" 0 > "$WORK/five" 2>/dev/null
has "BATCH stops before 1 cases.test.skips: run zig-std resume" five
[ "$(cat /tmp/zig-std.at)" = "1 n 1 0 0 0" ] || fail "the batch left $(cat /tmp/zig-std.at)"
if [ $# -ge 4 ]; then
	for lib in "$3/lib" "$LIB"; do
		"$ZIG" test --zig-lib-dir "$lib" -target x86_64-linux-musl -lc -static --libc "$3/libc.txt" \
			-fPIE -fcompiler-rt --test-runner "$HERE/runner.zig" "$HERE/cases.zig" \
			--test-no-exec -femit-bin="$WORK/for-nonos"
		if bash "$HERE/check-built.sh" "$WORK/for-nonos" "$4" > "$WORK/kept" 2>&1; then echo kept; else echo refused; fi
	done > "$WORK/verdicts"
	[ "$(tr '\n' ' ' < "$WORK/verdicts")" = "kept refused " ] || fail "check-built gave $(tr '\n' ' ' < "$WORK/verdicts")"
	grep -q "traps outside the NONOS C library" "$WORK/kept" || fail "the stock build was refused for another reason"
	echo "zig std runner check: check-built keeps the patched build and refuses the stock one"
fi
echo "zig std runner check: verdicts, leak, logged error, crash resumed, batch, done mark and place held"
