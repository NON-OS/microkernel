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
# Where the kernel maps the main stack (src/process/userspace/constants.rs),
# which main_stack_tests.c holds the library to.
kconst="$here/../../../../src/process/userspace/constants.rs"
ktop="$(sed -n 's/^pub const USER_STACK_BASE: u64 = \(0x[0-9A-Fa-f_]*\);$/\1/p' "$kconst" | tr -d _)"
ksize="$(sed -n 's/^pub const USER_STACK_SIZE: usize = \([0-9 *]*\);$/\1/p' "$kconst")"
[ -n "$ktop" ] && [ -n "$ksize" ] || { echo "run.sh: no USER_STACK_BASE or USER_STACK_SIZE in $kconst"; exit 1; }
KSTACK=(-DKERNEL_STACK_TOP="${ktop}UL" -DKERNEL_STACK_SIZE="($ksize)")
CF+=("${KSTACK[@]}")

sys_set() { # SRC-OVERLAY: SYS holds what sys_tests is built from, after the flags
	SYS=(-DCANCEL_SLICE_MS=2000 -I"$here/sys_include" "$1/src/nonos/sys.c" "$1/src/nonos/threads.c" "$1/src/nonos/rt_queue.c" "$1/src/nonos/map.c" "$1/src/nonos/map_file.c" "$1/src/nonos/protect.c" "$1/src/nonos/map_lock.c" "$1/src/nonos/map_table.c" "$1/src/nonos/futex2.c" "$1/src/nonos/futex_wake_op.c" "$1/src/nonos/futex_waitv.c" "$1/src/nonos/fd.c" "$1/src/nonos/console.c" "$1/src/nonos/sock.c" "$1/src/nonos/pipe.c" "$1/src/nonos/unix.c" "$1/src/nonos/poll.c" "$1/src/nonos/sig_wait.c" "$1/src/nonos/map_whole.c" "$1/src/nonos/zone_pack.c" "$1/src/nonos/tzif_sound.c" "$1/src/time/__map_file.c" "$1/src/nonos/spawn.c" "$1/src/nonos/spawn_form.c" "$1/src/nonos/spawn_root.c" "$1/src/nonos/start_blob.c" \
		"$1/src/nonos/locks.c" "$1/src/nonos/names.c" "$1/src/nonos/timer.c" "$1/src/nonos/sig.c" "$1/src/nonos/itimer.c" "$1/src/nonos/prio.c" "$1/src/nonos/ppid.c" "$1/src/nonos/statx.c" "$1/src/nonos/chown.c" "$1/src/nonos/dotdot.c" "$1/src/nonos/cancel_async.c" \
		"$1/src/nonos/epoll.c" "$1/src/nonos/epoll_calls.c" "$1/src/nonos/epoll_wait.c" "$1/src/nonos/eventfd.c" "$1/src/nonos/hints.c" "$1/src/nonos/vectored.c" "$1/src/nonos/memlock.c" "$1/src/nonos/memfd.c" "$1/src/nonos/sysinfo.c" "$1/src/nonos/cputime.c" "$1/src/nonos/thread_name.c" "$1/src/nonos/links.c" "$1/src/nonos/hard_link.c" "$1/src/nonos/hard_link_place.c" "$1/src/nonos/link_stat.c" "$1/src/nonos/list_kids.c" "$1/src/time/clock_getcpuclockid.c" "$1/src/thread/pthread_getcpuclockid.c" \
		"$1/src/signal/x86_64/__nonos_call_on_stack.s" "$here/fake.c" "$here/fake_links.c" "$here/fake_list_marks.c" "$here/fake_link_moves.c" "$here/fake_list.c" "$here/fake_stat_root.c" "$here/fake_ino.c" "$here/fake_clock.c" "$here/fake_futex.c" "$here/fake_mem.c" "$here/fake_protect.c" "$here/fake_ppid.c" "$here/sys_tests.c" "$here/itimer_tests.c" "$here/prio_tests.c" "$here/ppid_tests.c" "$here/cputime_tests.c" "$here/cpu_clock_id_tests.c" "$here/chown_tests.c" "$here/dotdot_tests.c" "$here/thread_name_tests.c" "$here/exit_group_tests.c" "$here/thread_sig_tests.c" "$here/thread_rt_tests.c" "$here/thread_rt_entry_tests.c" "$here/thread_hold_tests.c" "$here/thread_wait_tests.c" "$here/thread_entry_tests.c" "$here/thread_pipe_tests.c" "$here/sig_wait_tests.c" "$here/map_whole_tests.c" "$here/zone_pack_tests.c" "$here/zone_pack_lies_tests.c" "$here/tzif_tests.c" "$here/tzif_rule_tests.c" "$here/route_tests.c" "$here/map_fixed_tests.c" "$here/map_refused_tests.c" "$here/map_stale_tests.c" "$here/map_protect_tests.c" "$here/map_race_tests.c" "$here/map_exit_tests.c" "$here/map_file_tests.c" "$here/shm_tests.c" -DSHM_SOURCE="\"$1/src/mman/shm_open.c\"" "$here/sem_named_tests.c" -DSEM_OPEN_SOURCE="\"$1/src/thread/sem_open.c\"" -DSEM_UNLINK_SOURCE="\"$1/src/thread/sem_unlink.c\"" "$here/futex2_tests.c" "$here/futex_wake_op_tests.c" "$here/futex2_requeue_tests.c" "$here/futex_waitv_tests.c" "$here/futex_waitv_wake_tests.c" "$here/futex_waitv_gap_tests.c" "$here/futex_waitv_race_tests.c" \
		"$here/futex_waitv_order_tests.c" "$here/futex_waitv_stay_tests.c")
}

build() { # SRC-OVERLAY OUT-DIR
	"$CC" "${CF[@]}" -I"$here/stack_include" -c "$1/src/thread/pthread_getattr_np.c" -o "$2/getattr.o"
	"$CC" "${CF[@]}" "$1/src/nonos/fd.c" "$1/src/nonos/console.c" "$1/src/nonos/sock.c" "$1/src/nonos/pipe.c" "$1/src/nonos/unix.c" "$1/src/nonos/poll.c" "$1/src/nonos/sig_wait.c" "$1/src/nonos/spawn.c" "$1/src/nonos/spawn_form.c" "$1/src/nonos/spawn_root.c" "$1/src/nonos/start_blob.c" "$1/src/nonos/locks.c" "$1/src/nonos/names.c" "$1/src/nonos/timer.c" "$1/src/nonos/sig.c" "$1/src/nonos/itimer.c" "$1/src/nonos/statx.c" "$1/src/nonos/chown.c" "$1/src/nonos/dotdot.c" \
		"$1/src/nonos/epoll.c" "$1/src/nonos/epoll_calls.c" "$1/src/nonos/epoll_wait.c" "$1/src/nonos/eventfd.c" "$1/src/nonos/hints.c" "$1/src/nonos/vectored.c" "$1/src/nonos/memlock.c" "$1/src/nonos/memfd.c" "$1/src/nonos/sysinfo.c" "$1/src/nonos/threads.c" "$1/src/nonos/rt_queue.c" \
		"$1/src/signal/x86_64/__nonos_call_on_stack.s" "$here/fake.c" "$here/fake_list.c" "$here/fake_stat_root.c" "$here/fake_ino.c" "$here/fake_clock.c" "$here/fake_futex.c" "$here/fake_mem.c" "$here/fake_protect.c" "$here/fake_exit.c" "$here/fake_ppid.c" "$here/tests.c" "$here/statx_tests.c" "$here/epoll_tests.c" "$here/epoll_refusal_tests.c" "$here/eventfd_tests.c" "$here/opath_tests.c" "$here/dir_mode_tests.c" "$here/list_tests.c" "$here/hint_tests.c" "$here/sysinfo_abi_tests.c" "$here/memfd_tests.c" "$here/vectored_tests.c" "$here/sig_tests.c" "$here/statfs_tests.c" "$here/utime_tests.c" "$here/sock_loop_tests.c" \
		"$here/main_stack_tests.c" "$here/tool_form_tests.c" "$here/tool_form_fake.c" "$here/spawn_root_tests.c" "$here/start_blob_tests.c" "$here/spawn_form_tests.c" "$here/console_tests.c" "$here/race_tests.c" "$1/src/nonos/root_prefix.c" "$here/realpath_tests.c" "$here/realpath_unrooted_tests.c" "$here/realpath_link_tests.c" "$1/src/nonos/links.c" "$1/src/nonos/hard_link.c" "$1/src/nonos/hard_link_place.c" "$1/src/nonos/link_stat.c" "$1/src/nonos/list_kids.c" "$here/fake_links.c" "$here/link_tests.c" "$here/link_refusal_tests.c" "$here/hard_link_tests.c" "$here/hard_link_fd_tests.c" "$here/link_stat_tests.c" "$here/list_link_tests.c" "$here/list_link_page_tests.c" "$here/link_unlink_tests.c" "$here/link_move_tests.c" "$here/fake_list_marks.c" "$here/fake_link_moves.c" -DREALPATH_SOURCE="\"$1/src/misc/realpath.c\"" "$2/getattr.o" -lpthread -o "$2/tests"
	sys_set "$1"
	"$CC" "${CF[@]}" "${SYS[@]}" -lpthread -o "$2/sys_tests"
	"$CC" "${CF[@]}" -I"$here/sys_include" "$1/src/nonos/cancel_async.c" "$here/cancel_async_tests.c" -lpthread -o "$2/async_tests"
	"$CC" "${CF[@]}" -D__libc_start_main=fake_libc_start_main "$1/crt/crt1.c" \
		"$here/fake.c" "$here/fake_links.c" "$here/fake_list_marks.c" "$here/fake_link_moves.c" "$here/fake_list.c" "$here/fake_stat_root.c" "$here/fake_ino.c" "$here/fake_clock.c" "$here/fake_futex.c" "$here/fake_mem.c" "$here/fake_protect.c" "$here/fake_ppid.c" "$here/crt_tests.c" "$here/crt_hwcap_tests.c" "$here/crt_blob_tests.c" "$here/fake_root.c" "$here/crt_root_tests.c" "$1/src/nonos/root_prefix.c" "$here/root_prefix_tests.c" -lpthread -o "$2/crt_tests"
	"$CC" "${CF[@]}" "$1/dev/probe.c" "$here/probe_tests.c" -o "$2/probe_tests"
	"$CC" "${CF[@]}" "$1/src/thread/x86_64/__unmapself.s" "$1/src/thread/x86_64/__nonos_clone_raw.s" \
		"$1/src/signal/x86_64/__nonos_call_on_stack.s" "$here/exit_stack_tests.c" -Wl,-z,noexecstack -o "$2/exit_tests"
	"$CC" "${CF[@]}" -Dgetrandom=fake_getrandom "$1/src/nonos/arc4random.c" "$here/rand_tests.c" -o "$2/rand_tests"
	"$CC" "${CF[@]}" -I"$1/src/nonos" "$1/src/nonos/map_table.c" "$here/map_table_tests.c" -o "$2/map_table_tests"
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

# The threaded tests and the race fixes, under ThreadSanitizer.
. "$here/run_tsan.sh"

# The runner itself: a test that fills memory ends its batch (runner_fills.sh).
bash "$here/runner_fills.sh" "$work/runner-fills" || fails=$((fails + 1))
# A case that sets a limit gets both values and ends its batch (runner_limits.sh).
bash "$here/runner_limits.sh" "$work/runner-limits" || fails=$((fails + 1))

echo "== $fails problem(s)"
exit $((fails != 0))
