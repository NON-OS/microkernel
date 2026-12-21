"""The fixes of reverts.py for tkill and the waits it ends: the cancel of a
thread, and the signals one thread sends another
(adr/0007-thread-signals.md) with the table of threads.c, the take of
sig_taken.h, the refusals and waits of sys.c and the exit of a thread, as
the exact text each changed."""

from reverts_pipe_sig import PIPE_SIG
from reverts_rt import RT_REVERTS, RT_TSAN

SYS = "src/nonos/sys.c"
SIG = "src/nonos/sig.c"
CALLS = "src/nonos/sig_calls.h"
TAKEN = "src/nonos/sig_taken.h"
TABLE = "src/nonos/threads.c"
UNMAP = "src/thread/x86_64/__unmapself.s"


def case(name):
    return ("thread_" + name, "sys_tests")


# name: (test, binary, [(file, fixed text, text before the fix)])
THREAD_SIG = {
    # TLS read before the thread pointer is set.
    "thread-tls-enter": ("thread_signal_none_before_tls", "sys_tests", [
        (TAKEN, "\tif (libc.can_do_threads && ++depth == 1) take();", "\tif (++depth == 1) take();")]),
    "thread-tls-leave": ("thread_signal_none_before_tls", "sys_tests", [
        (TAKEN, "\tif (!libc.can_do_threads) return;\n", "")]),
    "cancel-masked": ("cancel_ends_wait", "sys_tests", [
        (SYS, "self()->canceldisable != PTHREAD_CANCEL_DISABLE;", "self()->canceldisable == 0;"),
    ]),
    "cancel-wake": ("cancel_ends_wait", "sys_tests", [
        (SYS, "\tif (sig == SIGCANCEL) cancel_wake((uint32_t)tid);\n", ""),
    ]),
    "cancel-disabled": ("cancel_disabled_sleeps", "sys_tests", [
        (SYS, "__pthread_self()->canceldisable != PTHREAD_CANCEL_DISABLE;", "1;"),
    ]),
    "cancel-timed-slice": ("cancel_timed_slice", "sys_tests", [
        (SYS, "\t\tif (cancellable && (!left || left > CANCEL_SLICE_MS)) left = CANCEL_SLICE_MS;\n", ""),
    ]),
    "async-from-tkill": ("cancel_marks_thread", "sys_tests", [
        (SYS, "(void)__nonos_cancel_async((uint32_t)tid);\n", "(void)0;\n"),
    ]),
    "thread-send": (*case("signal_in_target"), [
        (TABLE, "\tif (!r) __atomic_fetch_or(&threads[i].incoming, 1ULL << (sig - 1), __ATOMIC_RELEASE);\n", ""),
    ]),
    "thread-take": (*case("signal_in_target"), [
        (TAKEN, "\t\tpending |= __nonos_thread_take(slot);\n", ""),
    ]),
    "thread-main-entry": (*case("signal_to_main"), [
        (TABLE, "\tif (!main_entered && __nonos_pid) {", "\tif (0) {"),
    ]),
    "thread-pending": (*case("signal_blocked"), [
        (CALLS, "\t*set = pending | sent_here();\n", "\t*set = pending;\n"),
    ]),
    "thread-new-waits": (*case("signal_new_waits"), [
        (TAKEN, "if (i == 0 || (i > 0 && masked)) slot = i;", "slot = i;"),
    ]),
    "thread-masked": (*case("signal_new_waits"), [(CALLS, "\t\tmasked = 1;\n", "")]),
    "thread-depth": (*case("signal_nested"), [
        (TAKEN, "\tif (depth == 1) take();\n\tdepth--;", "\ttake();\n\tdepth--;"),
    ]),
    "thread-handler-depth": (*case("signal_handler_waits"), [(SIG, "\tdepth = 0;\n", "")]),
    "thread-refuse-kill": (*case("signal_refusals"), [
        (SYS, "\tif ((sig >= 32 && sig < RT_FIRST) || sig == SIGKILL) return -ENOSYS;\n", ""),
    ]),
    "thread-refuse-stop": (*case("signal_refusals"), [(SYS, "\tif (sig == SIGSTOP) return -EPERM;\n", "")]),
    "thread-probe-gone": (*case("signal_refusals"), [
        (SYS, " && (sig == 0 || sig == SIGCANCEL) && __nonos_thread_slot(tid) < 0) return -ESRCH;", " && 0) return -ESRCH;"),
    ]),
    "thread-fatal-main": (*case("signal_fatal_to_main"), [
        (SYS, "\tif (__nonos_signal_fatal(sig)) tid = __nonos_pid;\n", ""),
    ]),
    "thread-ended": (*case("signal_refusals"), [
        (TABLE, "\tif (i >= 0) threads[i].state = FREE;\n\tgive_lock();\n}\n\nhidden int", "\t(void)i;\n\tgive_lock();\n}\n\nhidden int"),
    ]),
    "thread-table-full": (*case("table_bounds"), [(TABLE, "\tint found = -EAGAIN;\n", "\tint found = 0;\n")]),
    "thread-late-name": (*case("table_bounds"), [
        (TABLE, "\tif (threads[i].state == RESERVED && threads[i].gen == gen) {\n",
                "\tif (threads[i].state == RESERVED) {\n"),
    ]),
    "thread-clone-failed": (*case("table_bounds"), [
        (TABLE, "\t\t} else {\n\t\t\tthreads[i].state = FREE;\n\t\t}\n", "\t\t}\n"),
    ]),
    "thread-futex-eintr": (*case("signal_ends_futex"), [
        (SYS, "return __nonos_futex_wait_until(slot, seen, deadline, 2);", "return __nonos_futex_wait_until(slot, seen, deadline, 1);"),
    ]),
    "thread-futex-wake": (*case("signal_ends_futex"), [
        (SYS, "\tif (!r) signal_wake((uint32_t)tid);\n", ""),
    ]),
    "thread-signal-uncounted": (*case("signal_ignored"), [
        (SYS, "\tif (!r) signal_wake((uint32_t)tid);\n", "\tif (!r) cancel_wake((uint32_t)tid);\n"),
    ]),
    "thread-taken-on-entry": (*case("signal_taken_on_entry"), [
        (TAKEN, "if (libc.can_do_threads && ++depth == 1) take();", "if (libc.can_do_threads) ++depth;"),
    ]),
    "thread-sleep-eintr": (*case("signal_ends_sleep"), [
        (SYS, "if (cancel_pending() || __nonos_signal_ends_wait()) {", "if (cancel_pending()) {"),
    ]),
    "thread-ignored": (*case("signal_ignored"), [
        (TAKEN, "if ((due & 1) && ends(sig, restarts)) return 1;", "if (due & 1) return 1;"),
    ]),
    "thread-blocked-wait": (*case("signal_ignored"), [
        (TAKEN, "__nonos_thread_sent(slot) & ~mask;", "__nonos_thread_sent(slot);"),
    ]),
    "thread-unmapself-ended": ("exit_stack_unmapped", "exit_tests", [
        (UNMAP, "\tcall __nonos_thread_ended\n", ""),
    ]),
}
THREAD_SIG |= RT_REVERTS

# The races ThreadSanitizer reports once a fix is out: a send the target
# takes outside the lock.
THREAD_SIG_TSAN = {
    "thread-send-atomic": ("thread_signal_senders", "sys_tests", [
        (TABLE, "__atomic_fetch_or(&threads[i].incoming, 1ULL << (sig - 1), __ATOMIC_RELEASE);",
                "threads[i].incoming |= 1ULL << (sig - 1);"),
    ]),
}
THREAD_SIG |= PIPE_SIG
THREAD_SIG_TSAN |= RT_TSAN
