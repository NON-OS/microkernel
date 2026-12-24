#!/usr/bin/env bash
# The ThreadSanitizer stage of run.sh, which reads this file in: it uses its
# here, overlay, work, CC, LIMIT, KSTACK and sys_set, and counts into its fails.
echo "== under ThreadSanitizer: the threaded tests pass, each race fix taken out is reported"
TF=(-g -O1 -fsanitize=thread -fno-omit-frame-pointer -ftrivial-auto-var-init=pattern
    -include "$here/shim.h" -I"$here/include" -I"$here" -Werror "${KSTACK[@]}")
tbuild() { # SRC-OVERLAY OUT-DIR BINARY
	if [ "$3" = sys_tests ]; then
		sys_set "$1"
		"$CC" "${TF[@]}" "${SYS[@]}" -lpthread -o "$2/sys_tests"
		return
	fi
	"$CC" "${TF[@]}" -I"$here/stack_include" -c "$1/src/thread/pthread_getattr_np.c" -o "$2/getattr.o"
	"$CC" "${TF[@]}" "$1/src/nonos/fd.c" "$1/src/nonos/console.c" "$1/src/nonos/sock.c" "$1/src/nonos/pipe.c" "$1/src/nonos/unix.c" "$1/src/nonos/poll.c" "$1/src/nonos/sig_wait.c" "$1/src/nonos/spawn.c" "$1/src/nonos/spawn_form.c" "$1/src/nonos/spawn_root.c" "$1/src/nonos/start_blob.c" "$1/src/nonos/locks.c" "$1/src/nonos/names.c" "$1/src/nonos/timer.c" "$1/src/nonos/sig.c" "$1/src/nonos/itimer.c" "$1/src/nonos/statx.c" "$1/src/nonos/chown.c" "$1/src/nonos/dotdot.c" \
		"$1/src/nonos/epoll.c" "$1/src/nonos/epoll_calls.c" "$1/src/nonos/epoll_wait.c" "$1/src/nonos/eventfd.c" "$1/src/nonos/hints.c" "$1/src/nonos/vectored.c" "$1/src/nonos/memlock.c" "$1/src/nonos/memfd.c" "$1/src/nonos/sysinfo.c" "$1/src/nonos/threads.c" "$1/src/nonos/rt_queue.c" \
		"$1/src/signal/x86_64/__nonos_call_on_stack.s" "$here/fake.c" "$here/fake_list.c" "$here/fake_stat_root.c" "$here/fake_ino.c" "$here/fake_clock.c" "$here/fake_futex.c" "$here/fake_mem.c" "$here/fake_protect.c" "$here/fake_exit.c" "$here/fake_ppid.c" "$here/tests.c" "$here/statx_tests.c" "$here/epoll_tests.c" "$here/epoll_refusal_tests.c" "$here/eventfd_tests.c" "$here/opath_tests.c" "$here/dir_mode_tests.c" "$here/list_tests.c" "$here/hint_tests.c" "$here/sysinfo_abi_tests.c" "$here/memfd_tests.c" "$here/vectored_tests.c" "$here/sig_tests.c" "$here/statfs_tests.c" "$here/utime_tests.c" "$here/sock_loop_tests.c" \
		"$here/main_stack_tests.c" "$here/tool_form_tests.c" "$here/tool_form_fake.c" "$here/spawn_root_tests.c" "$here/start_blob_tests.c" "$here/spawn_form_tests.c" "$here/console_tests.c" "$here/race_tests.c" "$1/src/nonos/root_prefix.c" "$here/realpath_tests.c" "$here/realpath_unrooted_tests.c" "$here/realpath_link_tests.c" "$1/src/nonos/links.c" "$1/src/nonos/hard_link.c" "$1/src/nonos/hard_link_place.c" "$1/src/nonos/link_stat.c" "$1/src/nonos/list_kids.c" "$here/fake_links.c" "$here/link_tests.c" "$here/link_refusal_tests.c" "$here/hard_link_tests.c" "$here/hard_link_fd_tests.c" "$here/link_stat_tests.c" "$here/list_link_tests.c" "$here/list_link_page_tests.c" "$here/link_unlink_tests.c" "$here/link_move_tests.c" "$here/fake_list_marks.c" "$here/fake_link_moves.c" -DREALPATH_SOURCE="\"$1/src/misc/realpath.c\"" "$2/getattr.o" -lpthread -o "$2/tests"
}
# Not here: the tests that cancel a thread from another one. The cancel flag
# is the volatile int of the musl struct pthread, read plainly by every wait
# of sys.c, which ThreadSanitizer reports whatever the wait does.
export TSAN_OPTIONS="halt_on_error=1 exitcode=66"
mkdir -p "$work/tsan-now"
tbuild "$overlay" "$work/tsan-now" tests
tbuild "$overlay" "$work/tsan-now" sys_tests
for test in l3_pwrite_race sock_state_race std_from_threads flags_race port_race tty_race pipe_threads poll_pipe socketpair_stream \
		path_race poll_doorbell poll_doorbell_lost poll_doorbell_local poll_doorbell_shared lock_wait eventfd_wakes \
		sys_tests:futex_waitv_woken sys_tests:futex_waitv_shared_count sys_tests:futex_waitv_gap_wake \
		sys_tests:futex_waitv_exit_wake sys_tests:futex_waitv_races sys_tests:futex_waitv_count_first sys_tests:futex_waitv_other_wake sys_tests:futex_wake_op_wakes \
		sys_tests:futex_waitv_async_cancel sys_tests:map_fixed_hole_held \
		sys_tests:map_lock_last_thread sys_tests:map_forget_while_mapping \
		sys_tests:map_protect_while_mapping sys_tests:thread_signal_senders sys_tests:thread_rt_senders sys_tests:itimer_other_thread; do
	binary=tests
	case "$test" in *:*) binary="${test%%:*}"; test="${test#*:}" ;; esac
	if timeout "$LIMIT" "$work/tsan-now/$binary" "$test" > "$work/tsan-now/$test.log" 2>&1; then
		echo "PASS $test (tsan)"
	else
		echo "FAIL $test (tsan)"; grep -m3 -E "WARNING|  #0|^  " "$work/tsan-now/$test.log" | sed 's/^/    /'; fails=$((fails + 1))
	fi
done
while read -r name test binary; do
	python3 "$here/reverts.py" "$name" "$overlay" "$work/tsan-$name/src"
	tbuild "$work/tsan-$name/src" "$work/tsan-$name" "$binary"
	# ThreadSanitizer sees a race only when both accesses are in its recent
	# history, so one run can miss a real one: a report in any of TSAN_TRIES
	# runs shows the race. The fixed code must pass every run above.
	caught=0
	for try in $(seq 1 "${TSAN_TRIES:-10}"); do
		if ! timeout "$LIMIT" "$work/tsan-$name/$binary" "$test" > "$work/tsan-$name/out.log" 2>&1; then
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
