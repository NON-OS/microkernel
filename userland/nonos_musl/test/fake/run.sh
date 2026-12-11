#!/usr/bin/env bash
# The file of the C library, socket and start code against lying fake services,
# on this host, under AddressSanitizer and UndefinedBehaviorSanitizer.
# Every test must pass on the code as it is, and each must fail once the fix
# it covers is taken back out (reverts.py): a test that passes either way
# proves nothing.
#
#     test/fake/run.sh [WORKDIR]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
overlay="$(cd "$here/../../overlay" && pwd)"
work="${1:-$(mktemp -d)}"
mkdir -p "$work"
CC="${CC:-gcc}"
# A test that hangs once its fix is taken out (a receive with no timeout)
# is caught by this limit; no test takes more than a few seconds.
LIMIT="${LIMIT:-30}"
CF=(-DVFS_MAX_FILE=1048576UL -g -O1 -fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer
    -ftrivial-auto-var-init=pattern
    -include "$here/shim.h" -I"$here/include" -I"$here" -Werror)
# -ftrivial-auto-var-init=pattern fills every local that is read before it is
# set with a non-zero pattern, so such a read shows as a wrong answer every
# time instead of whatever the stack held (the error of sock_get, for one).

build() { # SRC-OVERLAY OUT-DIR
	"$CC" "${CF[@]}" "$1/src/nonos/fd.c" "$1/src/nonos/sock.c" "$1/src/nonos/pipe.c" "$1/src/nonos/unix.c" "$1/src/nonos/poll.c" "$1/src/nonos/spawn.c" "$1/src/nonos/locks.c" "$1/src/nonos/names.c" "$1/src/nonos/timer.c" "$1/src/nonos/sig.c" "$1/src/nonos/statx.c" \
		"$1/src/nonos/epoll.c" "$1/src/nonos/epoll_calls.c" "$1/src/nonos/epoll_wait.c" "$1/src/nonos/hints.c" "$1/src/nonos/memlock.c" "$1/src/nonos/sysinfo.c" \
		"$1/src/signal/x86_64/__nonos_call_on_stack.s" "$here/fake.c" "$here/tests.c" "$here/statx_tests.c" "$here/epoll_tests.c" "$here/epoll_refusal_tests.c" "$here/hint_tests.c" "$here/sig_tests.c" "$here/statfs_tests.c" "$here/utime_tests.c" "$here/sock_loop_tests.c" -lpthread -o "$2/tests"
	"$CC" "${CF[@]}" -DCANCEL_SLICE_MS=2000 -I"$here/sys_include" "$1/src/nonos/sys.c" "$1/src/nonos/fd.c" "$1/src/nonos/sock.c" "$1/src/nonos/pipe.c" "$1/src/nonos/unix.c" "$1/src/nonos/poll.c" "$1/src/nonos/spawn.c" \
		"$1/src/nonos/locks.c" "$1/src/nonos/names.c" "$1/src/nonos/timer.c" "$1/src/nonos/sig.c" "$1/src/nonos/statx.c" "$1/src/nonos/cancel_async.c" \
		"$1/src/nonos/epoll.c" "$1/src/nonos/epoll_calls.c" "$1/src/nonos/epoll_wait.c" "$1/src/nonos/hints.c" "$1/src/nonos/memlock.c" "$1/src/nonos/sysinfo.c" \
		"$1/src/signal/x86_64/__nonos_call_on_stack.s" "$here/fake.c" "$here/sys_tests.c" "$here/route_tests.c" "$here/futex2_tests.c" "$here/futex2_requeue_tests.c" -lpthread -o "$2/sys_tests"
	"$CC" "${CF[@]}" -I"$here/sys_include" "$1/src/nonos/cancel_async.c" "$here/cancel_async_tests.c" -lpthread -o "$2/async_tests"
	"$CC" "${CF[@]}" -D__libc_start_main=fake_libc_start_main "$1/crt/crt1.c" \
		"$here/fake.c" "$here/crt_tests.c" "$here/crt_hwcap_tests.c" -lpthread -o "$2/crt_tests"
}

fails=0
mkdir -p "$work/now"
build "$overlay" "$work/now"
echo "== the code as it is: every test passes"
while read -r name test binary; do
	if timeout "$LIMIT" "$work/now/$binary" "$test" > "$work/now/$test.log" 2>&1; then
		echo "PASS $test"
	else
		echo "FAIL $test"; sed 's/^/    /' "$work/now/$test.log" | tail -5; fails=$((fails + 1))
	fi
done < <(python3 "$here/reverts.py" --list | sort -u -k2,2)
# A pending test fails on the code as it is, by design; it is checked below.

echo "== each fix taken back out: its test fails"
while read -r name test binary; do
	python3 "$here/reverts.py" "$name" "$overlay" "$work/$name/src"
	build "$work/$name/src" "$work/$name"
	if timeout "$LIMIT" "$work/$name/$binary" "$test" > "$work/$name/out.log" 2>&1; then
		echo "NOT CAUGHT $name: $test passes without the fix"; fails=$((fails + 1))
	else
		why="$(grep -m1 -E 'ERROR: AddressSanitizer|runtime error|^  ' "$work/$name/out.log" | sed 's/^ *//' || true)"
		[ -n "$why" ] || why="no answer within ${LIMIT} s"
		echo "CAUGHT $name: $test fails (${why:0:110})"
	fi
done < <(python3 "$here/reverts.py" --list)

echo "== waiting on a change outside the library: fails now, passes with it"
while read -r name test binary; do
	python3 "$here/reverts.py" "$name" "$overlay" "$work/$name/src"
	build "$work/$name/src" "$work/$name"
	now=pass; timeout "$LIMIT" "$work/now/$binary" "$test" > "$work/$name/now.log" 2>&1 || now=fail
	with=pass; timeout "$LIMIT" "$work/$name/$binary" "$test" > "$work/$name/with.log" 2>&1 || with=fail
	if [ "$now" = fail ] && [ "$with" = pass ]; then
		echo "PENDING $name: $test fails now and passes with the change"
	else
		echo "WRONG $name: $test is $now now and $with with the change"; fails=$((fails + 1))
	fi
done < <(python3 "$here/reverts.py" --pending)

echo "== under ThreadSanitizer: the threaded tests pass, each race fix taken out is reported"
TF=(-g -O1 -fsanitize=thread -fno-omit-frame-pointer -ftrivial-auto-var-init=pattern
    -include "$here/shim.h" -I"$here/include" -I"$here" -Werror)
tbuild() { # SRC-OVERLAY OUT-DIR
	"$CC" "${TF[@]}" "$1/src/nonos/fd.c" "$1/src/nonos/sock.c" "$1/src/nonos/pipe.c" "$1/src/nonos/unix.c" "$1/src/nonos/poll.c" "$1/src/nonos/spawn.c" "$1/src/nonos/locks.c" "$1/src/nonos/names.c" "$1/src/nonos/timer.c" "$1/src/nonos/sig.c" "$1/src/nonos/statx.c" \
		"$1/src/nonos/epoll.c" "$1/src/nonos/epoll_calls.c" "$1/src/nonos/epoll_wait.c" "$1/src/nonos/hints.c" "$1/src/nonos/memlock.c" "$1/src/nonos/sysinfo.c" \
		"$1/src/signal/x86_64/__nonos_call_on_stack.s" "$here/fake.c" "$here/tests.c" "$here/statx_tests.c" "$here/epoll_tests.c" "$here/epoll_refusal_tests.c" "$here/hint_tests.c" "$here/sig_tests.c" "$here/statfs_tests.c" "$here/utime_tests.c" "$here/sock_loop_tests.c" -lpthread -o "$2/tests"
}
export TSAN_OPTIONS="halt_on_error=1 exitcode=66"
mkdir -p "$work/tsan-now"
tbuild "$overlay" "$work/tsan-now"
for test in l3_pwrite_race sock_state_race std_from_threads flags_race port_race tty_race pipe_threads poll_pipe socketpair_stream \
		path_race poll_doorbell poll_doorbell_lost poll_doorbell_local poll_doorbell_shared lock_wait; do
	if timeout "$LIMIT" "$work/tsan-now/tests" "$test" > "$work/tsan-now/$test.log" 2>&1; then
		echo "PASS $test (tsan)"
	else
		echo "FAIL $test (tsan)"; grep -m3 -E "WARNING|  #0|^  " "$work/tsan-now/$test.log" | sed 's/^/    /'; fails=$((fails + 1))
	fi
done
while read -r name test binary; do
	python3 "$here/reverts.py" "$name" "$overlay" "$work/tsan-$name/src"
	tbuild "$work/tsan-$name/src" "$work/tsan-$name"
	# ThreadSanitizer sees a race only when both accesses are in its recent
	# history, so one run can miss a real one: a report in any of TSAN_TRIES
	# runs shows the race. The fixed code must pass every run above.
	caught=0
	for try in $(seq 1 "${TSAN_TRIES:-10}"); do
		if ! timeout "$LIMIT" "$work/tsan-$name/tests" "$test" > "$work/tsan-$name/out.log" 2>&1; then
			caught=$try; break
		fi
	done
	if [ "$caught" = 0 ]; then
		echo "NOT CAUGHT $name: $test passes under tsan without the fix, ${TSAN_TRIES:-10} runs"; fails=$((fails + 1))
	else
		why="$(grep -m1 -E 'WARNING: ThreadSanitizer|^  ' "$work/tsan-$name/out.log" | sed 's/^ *//' || true)"
		echo "CAUGHT $name: $test fails (${why:0:110})"
	fi
done < <(python3 "$here/reverts.py" --tsan)

# The runner itself: a test that fills memory ends its batch (runner_fills.sh).
bash "$here/runner_fills.sh" "$work/runner-fills" || fails=$((fails + 1))

echo "== $fails problem(s)"
exit $((fails != 0))
