"""The reverts of itimer.c (setitimer, getitimer and pause) and of the
lines of sys.c and sig_taken.h that reach it, in the form of reverts.py:
name -> (test, binary, [(file, fixed, before)])."""

SYS = "src/nonos/sys.c"
TAKEN = "src/nonos/sig_taken.h"
TIMER = "src/nonos/itimer.c"
RUNS, OTHER, WAITS, REF = "itimer_runs", "itimer_other_thread", "itimer_ends_waits", "itimer_refusals"
TAKE = "\tif (own_slot() >= 0 && !(mask & BIT(SIGALRM)) && __nonos_alarm_take()) {"
PAUSE = ("#ifdef SYS_pause\n\tcase SYS_pause:\n\t\twhile (!__nonos_signal_ends_wait()) "
         "__nonos_sleep_ms(CANCEL_SLICE_MS), __nonos_end_if_exiting();\n\t\treturn -EINTR;\n#endif\n")

ITIMER = {
    # setitimer and getitimer were ENOSYS, so alarm never rang.
    "itimer-routed": (RUNS, "sys_tests", [
        (SYS, "__nonos_mem_syscall, __nonos_itimer_syscall,\n", "__nonos_mem_syscall,\n"),
    ]),
    "itimer-taken": (RUNS, "sys_tests", [(TAKEN, TAKE, "\tif (0) {")]),
    "itimer-one-shot": (RUNS, "sys_tests", [
        (TIMER, "every_ms ? due_ms + every_ms * ((now - due_ms) / every_ms + 1) : 0", "now + every_ms"),
    ]),
    "itimer-disarm": (RUNS, "sys_tests", [(TIMER, "value ? now + value : 0", "now + value")]),
    "itimer-old-interval": (RUNS, "sys_tests", [
        (TIMER, "tv_of(was_every, &old->it_interval)", "tv_of(every_ms, &old->it_interval)"),
    ]),
    # A thread that blocks SIGALRM took it and held it from one that did not.
    "itimer-mask": (OTHER, "sys_tests", [(TAKEN, TAKE, "\tif (own_slot() >= 0 && __nonos_alarm_take()) {")]),
    "itimer-ends-sleep": (WAITS, "sys_tests", [
        (TAKEN, "\tif (!(mask & BIT(SIGALRM)) && __nonos_alarm_expired() && ends(SIGALRM, restarts)) return 1;\n", ""),
    ]),
    "itimer-ignored-wait": (WAITS, "sys_tests", [(TAKEN, " && ends(SIGALRM, restarts)", "")]),
    "itimer-pause": (WAITS, "sys_tests", [(TIMER, PAUSE, "")]),
    "itimer-cpu-refused": (REF, "sys_tests", [
        (TIMER, "\tif (which == ITIMER_VIRTUAL || which == ITIMER_PROF) return -ENOSYS;\n", ""),
    ]),
    "itimer-usec-range": (REF, "sys_tests", [(TIMER, " || tv->tv_usec >= 1000000", "")]),
    "itimer-negative": (REF, "sys_tests", [(TIMER, "tv->tv_sec < 0 || ", "")]),
    "itimer-null-get": (REF, "sys_tests", [(TIMER, "if (r || !cur) return r ? r : -EFAULT;", "if (r) return r;")]),
    "itimer-null-disarm": (REF, "sys_tests", [(TIMER, "if (nv && ((value", "if (((value")]),
    "itimer-round-up": (REF, "sys_tests", [(TIMER, "(tv->tv_usec + 999) / 1000", "tv->tv_usec / 1000")]),
}
