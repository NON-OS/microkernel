"""The reverts of the pipe and poll waits a signal ends (sig_wait.c, the
waits of pipe.c and poll.c, and the restart rule of sig_taken.h), in the
form of reverts.py: name -> (test, binary, [(file, fixed, before)])."""

PIPE = "src/nonos/pipe.c"
POLL = "src/nonos/poll.c"
TAKEN = "src/nonos/sig_taken.h"
WAIT = "src/nonos/sig_wait.c"
READ, WRITE = "pipe_signal_ends_read", "pipe_signal_ends_write"
POLLS, CHILD = "poll_signal_ends_wait", "pipe_signal_ends_child_read"
WAKES, DEADLINE = "sig_wait_counts_wakes", "sig_wait_deadline"
PIPE_WAIT = "\t__nonos_cond_wait(&p->moved, &p->m, 0);"
READ_WAIT = "if (__nonos_cond_wait_ms(&p->moved, &p->m, -1, 1) == EINTR) return -EINTR;"
POLL_WAIT = "woke = __nonos_cond_wait_ms(&ready_c, &ready_m, nap, 0);"

PIPE_SIG = {
    # A blocked read of an empty pipe never ended: Ruby's readpartial in
    # Timeout.timeout hung.
    "pipe-read-signal": (READ, "sys_tests", [(PIPE, "\t\t" + READ_WAIT, "\t" + PIPE_WAIT)]),
    "pipe-read-restarts": (READ, "sys_tests", [(PIPE, READ_WAIT, READ_WAIT.replace("-1, 1)", "-1, 0)"))]),
    "restart-flag": (READ, "sys_tests", [
        (TAKEN, "return !restarts || a.handler == SIG_DFL || !(a.flags & SA_RESTART);", "return 1;"),
    ]),
    "pipe-child-signal": (CHILD, "sys_tests", [(PIPE, "if (nap(p, ms)) return -EINTR;", "nap(p, ms);")]),
    "pipe-write-signal": (WRITE, "sys_tests", [
        (PIPE, "\t\t\tif (__nonos_cond_wait_ms(&p->moved, &p->m, -1, 1) == EINTR) break;", "\t\t" + PIPE_WAIT),
    ]),
    "pipe-write-none": (WRITE, "sys_tests", [
        (PIPE, "return done ? (long)done : -EINTR;   /* a signal ended the wait before any went in */",
               "return done;"),
    ]),
    "pipe-send-signal": (WRITE, "sys_tests", [
        (PIPE, "\t\tif (__nonos_cond_wait_ms(&p->moved, &p->m, -1, 1) == EINTR) { pthread_mutex_unlock(&p->m); "
               "return -EINTR; }", "\t" + PIPE_WAIT),
    ]),
    "poll-signal": (POLLS, "sys_tests", [(POLL, "if (woke == EINTR) { r = -EINTR; break; }", "(void)woke;")]),
    "poll-restarts": (POLLS, "sys_tests", [(POLL, POLL_WAIT, POLL_WAIT.replace("nap, 0)", "nap, 1)"))]),
    "wait-looks": (READ, "sys_tests", [
        (WAIT, "\t\tif (restarts ? __nonos_signal_ends_call() : __nonos_signal_ends_wait()) return EINTR;\n", ""),
    ]),
    "wait-slices": (READ, "sys_tests", [(WAIT, "long slice = CANCEL_SLICE_MS;", "long slice = 86400000;")]),
    "wait-deadline": ("poll_watch_absent", "tests", [(WAIT, "\t\t\tif (left <= 0) return ETIMEDOUT;\n", "")]),
    "wait-deadline-own": (DEADLINE, "sys_tests", [(WAIT, "\t\t\tif (left < slice) slice = left;\n", "")]),
    # A slice that timed out as it was woken slept on and lost the wake.
    "wait-wakes-seen": (WAKES, "sys_tests", [
        (WAIT, "\t\tif (__atomic_load_n(&wakes, __ATOMIC_SEQ_CST) != seen) return 0;\n", ""),
    ]),
    "wait-wake-counts": (WAKES, "sys_tests", [(WAIT, "\t__atomic_fetch_add(&wakes, 1, __ATOMIC_SEQ_CST);\n", "")]),
}
