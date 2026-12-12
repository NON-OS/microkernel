#!/usr/bin/env bash
# The official Lua test suite on this Linux host, plain and under the call
# probe; test/run.sh calls it:
#   userland/nonos_lua/test/host.sh LINUX_OUT WORK KEPT LUA_SRC
# LINUX_OUT is a directory build.sh made for linux on the stock C library,
# LUA_SRC the src directory of the pinned Lua release.
# all.lua runs in the portable mode the suite documents (_U=true) and must
# end as all.expected says; lua-test must give the records of
# lua-test.expected, lua-test started with no environment as the Terminal
# of NONOS starts it. Each runs plain, the reference, and again under
# probe.sh, held to the calls the NONOS C library has a case for and to
# its refusals (rules.h), where it must end the same way and leave no call
# without a case; the refusals it met are kept. all.lua also runs
# on the C library of this host, where it must reach its final OK. The
# logs and one summary line go to KEPT.
set -euo pipefail
LINUX="$(cd "$1" && pwd)" WORK="$2" KEPT="$3" SRC="$4"
HERE="$(cd "$(dirname "$0")" && pwd)"
fail() { echo "nonos_lua test: $*" >&2; exit 1; }
LUA="$LINUX/lua"

# package.loadlib refuses, and says why: there is no dynamic loader.
"$LUA" -e 'print(package.loadlib("./none.so", "luaopen_none"))' > "$WORK/loadlib"
grep -q "^nil	dynamic libraries not enabled; check your Lua installation	absent$" "$WORK/loadlib" ||
	fail "package.loadlib answered: $(cat "$WORK/loadlib")"

# The probe looks at every call: one the C library has no case for is named
# and refused, and runs on this host when it is not probed.
mkdir "$WORK/probe-bite"
"$LUA_HOST_CC" -O2 -o "$WORK/unanswered" "$HERE/unanswered.c"
[ "$("$WORK/unanswered")" = "personality answered" ] || fail "this host refuses personality itself"
[ "$("$HERE/probe.sh" "$WORK/probe-bite" "$WORK/unanswered")" = "personality ENOSYS" ] || fail "the probe let personality through"
grep -q " personality 1$" "$WORK/probe-bite/unanswered" || fail "the probe did not name personality"
# A call or an argument the C library refuses comes back with its errno.
mkdir "$WORK/probe-refusal"
"$LUA_HOST_CC" -O2 -o "$WORK/refused" "$HERE/refused.c"
[ "$("$WORK/refused" | sed 's/.* //' | sort -u)" = answered ] || fail "this host refuses what refused.c asks"
bash "$HERE/probe.sh" "$WORK/probe-refusal" "$WORK/refused" > "$WORK/refused.out"
printf '%s\n' "processor time EINVAL" "file mapping ENODEV" "mremap ENOSYS" | diff -u - "$WORK/refused.out" ||
	fail "the probe did not refuse as the C library does"
printf '%s\n' "mmap ENODEV 1" "mremap ENOSYS 1" "clock_gettime EINVAL 1" | diff -u - "$WORK/probe-refusal/refused" ||
	fail "the probe did not name its refusals"
[ ! -s "$WORK/probe-refusal/unanswered" ] || fail "a refusal was named as a call with no case"
# os.clock is clock, the processor time: -1 over CLOCKS_PER_SEC under the probe.
bash "$HERE/probe.sh" "$WORK/probe-refusal" "$LUA" -e 'print(os.clock())' > "$KEPT/os-clock.probe"
[ "$(cat "$KEPT/os-clock.probe")" = "-1e-06" ] || fail "os.clock under the probe: $(cat "$KEPT/os-clock.probe")"

# How a run of all.lua ended: its final OK, or the error that stopped it.
ended() { # OUT ERR
	if grep -qx "final OK !!!" "$1"; then echo "final OK !!!"; else
		sed -n 's/^.*lua[^:]*: \(.*\)$/\1/p' "$2" | head -n 1; fi
}
all() { # NAME COMMAND...: all.lua in a copy of the suite of its own
	local name="$1"
	shift
	mkdir "$WORK/$name"
	cp "$LINUX"/suite/*.lua "$WORK/$name/"
	(cd "$WORK/$name" && "$@" -e "_U=true" all.lua > "$KEPT/all-$name.log" 2> "$KEPT/all-$name.err") || true
	ended "$KEPT/all-$name.log" "$KEPT/all-$name.err" > "$KEPT/all-$name.ended"
}
records() { grep -a '^\(SKIP\|PASS\|FAIL\|CRASH\|BATCH\|SUMMARY\) ' "$1" || true; }
runner() { # NAME bare|host COMMAND...: lua-test with a place of its own, no environment or this one
	local name="$1"
	local -a start=(env)
	[ "$2" = bare ] && start+=(-i)
	shift 2
	mkdir "$WORK/root-$name"
	"${start[@]}" LUA_TEST_ROOT="$WORK/root-$name" "$@" > "$KEPT/lua-test-$name.log" 2> "$KEPT/lua-test-$name.err" || true
	records "$KEPT/lua-test-$name.log" > "$KEPT/lua-test-$name.records"
}

# The C library of this host: the suite reaches its end there.
objs=()
for c in "$SRC"/*.c; do [ "$(basename "$c")" = luac.c ] || objs+=("$c"); done
cc -O2 -std=gnu99 -DLUA_USE_POSIX -o "$WORK/lua-system" "${objs[@]}" -lm
all system "$WORK/lua-system"
[ "$(cat "$KEPT/all-system.ended")" = "final OK !!!" ] || fail "all.lua on the C library of this host: $(cat "$KEPT/all-system.ended")"

mkdir "$WORK/probe-all" "$WORK/probe-runner"
all reference "$LUA"
all probe "$HERE/probe.sh" "$WORK/probe-all" "$LUA"
# The reference starts lua-test with no environment, as the Terminal of NONOS
# starts a tool; the probe runs it with the environment of this host.
runner reference bare "$LINUX/lua-test"
runner probe host "$HERE/probe.sh" "$WORK/probe-runner" "$LINUX/lua-test"
cat "$WORK/probe-all/unanswered" "$WORK/probe-runner/unanswered" | sort -u > "$KEPT/unanswered"
cat "$WORK/probe-all/refused" "$WORK/probe-runner/refused" | awk '{print $1, $2}' | sort -u > "$KEPT/refused"
for name in reference probe; do
	diff -u "$HERE/all.expected" "$KEPT/all-$name.ended" || fail "all.lua, $name: ended another way"
	diff -u "$HERE/lua-test.expected" "$KEPT/lua-test-$name.records" || fail "lua-test, $name: other records"
done
[ ! -s "$KEPT/unanswered" ] || fail "calls the NONOS C library does not answer: $(tr '\n' ';' < "$KEPT/unanswered")"
echo "all.lua on the host C library: final OK; on the stock C library, plain and probed: $(cat "$HERE/all.expected");" \
	"lua-test plain and probed: $(tail -n 1 "$HERE/lua-test.expected"); no call without a case;" \
	"refused under the probe: $(paste -sd, "$KEPT/refused" | sed 's/,/, /g')" > "$KEPT/summary"
