#!/usr/bin/env bash
# The lua-test runner (runner.c), checked on this Linux host over the small
# suite of fixture/:
#   userland/nonos_lua/suite/check.sh LINUX_OUT
# LINUX_OUT is a directory build.sh made for linux: its compiler line,
# liblua.a and runner object are used, with fixture/ carried in place of the
# Lua suite (and tracegc.lua of the suite, which the driver starts). Held:
# each verdict, what driver.lua holds a file to (its return value, the
# global debug left alone, the way it is loaded), a file that ends the
# process resumed as a CRASH, the counts carried over, the summary, the
# done mark (written, cleared by a new run, and a failure to do either),
# the batch stop at a case boundary, and where the monotonic clock stops
# answering (clock_stop.c), a start from a given case, a case list that is
# not readable refused, and the PATH of a run started with no environment
# (shell_path.h).
set -euo pipefail
LINUX="$(cd "$1" && pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
CC="${LUA_HOST_CC:?nonos_lua: LUA_HOST_CC names the compiler LINUX_OUT was built with}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "lua-test runner check: $*" >&2; exit 1; }
build() { # SUITE_DIR PROGRAM [LINK FLAGS...]
	(cd "$ROOT/tools" && python3 -m nonos_lua.embed "$1") > "$WORK/data.c"
	"$CC" -c -O2 -I "$HERE" -o "$WORK/data.o" "$WORK/data.c"
	"$CC" -o "$2" "$LINUX/obj/runner.o" "$WORK/data.o" "$LINUX/liblua.a" "${@:3}"
}
mkdir "$WORK/suite" "$WORK/place"
cp "$HERE"/fixture/* "$HERE/driver.lua" "$LINUX/suite/tracegc.lua" "$WORK/suite/"
build "$WORK/suite" "$WORK/cases"
export LUA_TEST_ROOT="$WORK/place"
has() { grep -qxF "$1" "$WORK/$2" || { cat "$WORK/$2" >&2; fail "$2 lacks: $1"; }; }
at() { [ "$(tr -s ' ' < "$WORK/place/lua-test.at")" = "$1" ] || fail "the place is $(cat "$WORK/place/lua-test.at"), not $1"; }

# The first run ends inside case 5, before any summary.
if "$WORK/cases" > "$WORK/one" 2>/dev/null; then fail "the run did not end at case 5"; fi
has "SKIP left.lua: a file the list leaves out" one
has "PASS passes.lua" one
has "FAIL fails.lua (fails.lua:1: the file raised this)" one
has "FAIL wrong.lua (driver.lua:33: wrong.lua returned 3, not 5)" one
has "FAIL debugs.lua (driver.lua:38: debugs.lua defined the global debug)" one
has "FAIL shallow.lua (driver.lua:31: shallow.lua did not return deep)" one
has "RUN 5 ends.lua" one
! grep -q SUMMARY "$WORK/one" || fail "a summary before the end"
at " 5 r 1 4 0"
# The resume names the crash and finishes after it, the counts carried over.
if "$WORK/cases" resume > "$WORK/two" 2>/dev/null; then fail "a run with failures exited 0"; fi
has "CRASH ends.lua (it ended the process or was stopped)" two
has "PASS after.lua" two
has "PASS stripped.lua" two
has "SUMMARY total 9 pass 3 fail 4 crash 1 timeout 0 skip 1" two
! grep -q "^SKIP" "$WORK/two" || fail "a resume named the skips again"
[ -e "$WORK/place/lua-test.done" ] || fail "no done mark"
"$WORK/cases" resume > "$WORK/three" 2>/dev/null || fail "a finished run resumed with an error"
has "SUMMARY total 9 pass 3 fail 4 crash 1 timeout 0 skip 1" three
# A start from a given case runs from there; one past the last case runs
# none and gives the summary; one past that is refused.
"$WORK/cases" 6 > "$WORK/four" 2>/dev/null || fail "cases 6 and 7 failed"
has "RUN 6 after.lua" four
has "SUMMARY total 9 pass 2 fail 0 crash 0 timeout 0 skip 1" four
! grep -q "^RUN [0-5] " "$WORK/four" || fail "a start from 6 ran an earlier case"
"$WORK/cases" 8 > "$WORK/five" 2>/dev/null || fail "a start past the last case failed"
has "SUMMARY total 9 pass 0 fail 0 crash 0 timeout 0 skip 1" five
! grep -q "^RUN" "$WORK/five" || fail "a start past the last case ran one"
if "$WORK/cases" 9 > "$WORK/five" 2>/dev/null; then fail "a start from case 9 was taken"; fi
has "lua-test: usage: lua-test [resume | N], N from 0 to 8" five
# A new run clears the done mark of the last. A batch of 0 s stops after
# one case, at a case boundary, and the resume goes on from there.
LUA_TEST_BATCH=0 "$WORK/cases" 6 > "$WORK/six" 2>/dev/null || fail "a batch stop is not an error"
has "BATCH stops before 7 stripped.lua: run lua-test resume" six
at " 7 n 1 0 0"
[ ! -e "$WORK/place/lua-test.done" ] || fail "a new run kept the done mark of the last"
# A clock that stops answering ends the batch at the next case boundary; one
# that never answers stops the run before any case.
build "$WORK/suite" "$WORK/clock" -Wl,--wrap=clock_gettime "$HERE/clock_stop.c"
LUA_TEST_CLOCK_STOP=2 "$WORK/clock" 6 > "$WORK/clock-out" 2>/dev/null || fail "a stopped clock is an error"
has "BATCH stops before 7 stripped.lua: run lua-test resume" clock-out
if LUA_TEST_CLOCK_STOP=1 "$WORK/clock" 6 > "$WORK/clock-out" 2>/dev/null; then fail "a run without a clock was taken"; fi
has "lua-test: no monotonic clock: Invalid argument" clock-out
! grep -q "^RUN" "$WORK/clock-out" || fail "a case ran without a clock"
# A done mark that cannot be written is said; one that cannot be cleared stops the run.
ln -s "$WORK/none/done" "$WORK/place/lua-test.done"
"$WORK/cases" resume > "$WORK/seven" 2>/dev/null || fail "the resume after a batch failed"
has "PASS stripped.lua" seven
has "DONE mark not written: No such file or directory" seven
has "SUMMARY total 9 pass 2 fail 0 crash 0 timeout 0 skip 1" seven
rm "$WORK/place/lua-test.done"
mkdir "$WORK/place/lua-test.done"
if "$WORK/cases" > "$WORK/eight" 2>/dev/null; then fail "a run started over a done mark it could not clear"; fi
grep -q "^lua-test: could not clear .*/lua-test.done: " "$WORK/eight" || fail "the done mark not cleared was not said"
! grep -q "^RUN" "$WORK/eight" || fail "a case ran over a done mark not cleared"
rmdir "$WORK/place/lua-test.done"
# driver.lua loads a file as its case says: plain, or through string.dump, stripped or not.
for how in "plain:" "dump:dump false" "strip:dump true"; do
	(cd "$WORK/suite" && "$LINUX/lua" -e 'local d = string.dump
		string.dump = function(f, s) io.stderr:write("dump ", tostring(s), "\n") return d(f, s) end' \
		driver.lua passes.lua "${how%%:*}" - 2>&1 > /dev/null | grep '^dump' || true) > "$WORK/how"
	[ "$(cat "$WORK/how")" = "${how#*:}" ] || fail "${how%%:*}: driver.lua loaded the file another way: $(cat "$WORK/how")"
done
# A list with a line of no known kind, or a file that is not carried, refuses the run.
for bad in "walk passes.lua plain -" "run missing.lua plain -" "run passes.lua fast -"; do
	echo "$bad" >> "$WORK/suite/cases.txt"
	build "$WORK/suite" "$WORK/bad"
	if "$WORK/bad" > "$WORK/nine" 2>/dev/null; then fail "taken: $bad"; fi
	has "lua-test: the carried case list is not readable" nine
	sed -i '$d' "$WORK/suite/cases.txt"
done
# A run started with no environment, as the Terminal starts a tool, has PATH
# /capsules; a PATH that is given is kept.
mkdir "$WORK/path" "$WORK/path-place"
cp "$HERE/driver.lua" "$LINUX/suite/tracegc.lua" "$WORK/path/"
echo 'assert(os.getenv"PATH" == "/capsules", os.getenv"PATH")' > "$WORK/path/path.lua"
echo "run path.lua plain -" > "$WORK/path/cases.txt"
build "$WORK/path" "$WORK/path-cases"
env -i LUA_TEST_ROOT="$WORK/path-place" "$WORK/path-cases" > "$WORK/ten" 2>/dev/null || fail "no PATH set with none given"
has "PASS path.lua" ten
if env -i PATH=/given LUA_TEST_ROOT="$WORK/path-place" "$WORK/path-cases" > "$WORK/ten" 2>/dev/null; then fail "a given PATH was replaced"; fi
has "FAIL path.lua (path.lua:1: /given)" ten
echo "lua-test runner check: verdicts, the driver, crash resumed, summary, done mark, batch, a stopped clock, start, a bad list and PATH held"
