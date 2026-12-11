"""The futex_waitv fixes of reverts.py (futex_waitv.c, its dispatch and the
wake of sys.c that tells it), as the exact text each changed."""

SYS = "src/nonos/sys.c"
W = "src/nonos/futex_waitv.c"
CHECKS = ("futex_waitv_checks", "sys_tests")
ORDER = ("futex_waitv_compare_last", "sys_tests")
ASYNC = ("futex_waitv_async_cancel", "sys_tests")
# The order of the waiter (futex_waitv.c) and of the waker (sys.c).
WATCH = "\twatch(slot, nr, 1);\n"
GEN = "\tunsigned gen = __atomic_load_n(&waitv_gen, __ATOMIC_SEQ_CST);\n"
SEEN = "\tfor (unsigned i = 0; i < nr; i++) seen[i] = __atomic_load_n(slot[i], __ATOMIC_SEQ_CST);\n"
COMPARE = "\tlong r = compare(v, nr);\n"
COUNT = "\t__atomic_fetch_add(slot, 1, __ATOMIC_SEQ_CST);\n"
TRAP = "\tlong r = __nonos_trap(MK_FUTEX_WAKE, (long)slot, 0, 0, 0, 0, 0);\n"

# name: (test, binary, [(file, fixed text, text before the fix)])
WAITV = {
    "waitv-dispatch": (*CHECKS, [
        (SYS, "\tcase SYS_futex_waitv: return __nonos_futex_waitv((void *)a, b, c, (void *)d, e);\n", ""),
    ]),
    "waitv-flags": (*CHECKS, [(W, "\tif (flags) return -EINVAL;\n", "")]),
    "waitv-count-max": (*CHECKS, [(W, "nr > WAITV_MAX || ", "")]),
    "waitv-count-none": (*CHECKS, [(W, "!nr || ", "")]),
    "waitv-count-null": (*CHECKS, [(W, " || !v) return -EINVAL;", ") return -EINVAL;")]),
    "waitv-clock": (*CHECKS, [
        (W, "\tif (at && clockid != CLOCK_REALTIME && clockid != CLOCK_MONOTONIC) return -EINVAL;\n", ""),
    ]),
    "waitv-time": (*CHECKS, [
        (W, "\tif (at && (at->tv_sec < 0 || at->tv_nsec < 0 || at->tv_nsec >= 1000000000)) return -EINVAL;\n", ""),
    ]),
    "waitv-entry-flags": (*CHECKS, [
        (W, "\t\tif ((v[i].flags & ~(FUTEX2_SIZE_MASK | FUTEX2_NUMA | FUTEX2_PRIVATE)) || v[i].reserved) return -EINVAL;\n",
            "\t\tif (v[i].reserved) return -EINVAL;\n"),
    ]),
    "waitv-reserved": (*CHECKS, [(W, " || v[i].reserved) return -EINVAL;", ") return -EINVAL;")]),
    "waitv-size": (*CHECKS, [
        (W, "\t\tif ((v[i].flags & FUTEX2_SIZE_MASK) != FUTEX2_SIZE_U32 || (v[i].flags & FUTEX2_NUMA)) return -EINVAL;\n", ""),
    ]),
    "waitv-fit": (*CHECKS, [(W, "\t\tif (v[i].val >> 32) return -EINVAL;\n", "")]),
    "waitv-align": (*CHECKS, [(W, "\t\tif (v[i].uaddr & 3) return -EINVAL;\n", "")]),
    "waitv-fault": (*CHECKS, [(W, "\t\tif (!word) return -EFAULT;\n", "")]),
    "waitv-compare": (*CHECKS, [
        (W, "\t\tif (__atomic_load_n(word, __ATOMIC_SEQ_CST) != (uint32_t)v[i].val) return -EAGAIN;\n", ""),
    ]),
    "waitv-unwatch": (*CHECKS, [(W, "\twatch(slot, nr, -1U);\n", "")]),
    "waitv-realtime": ("futex_waitv_times", "sys_tests", [
        (W, "clockid == CLOCK_REALTIME ? __nonos_now_wall_ms() : __nonos_now_mono_ms()", "__nonos_now_wall_ms()"),
    ]),
    "waitv-told": ("futex_waitv_woken", "sys_tests", [
        (SYS, "\tr = (r < 0 ? 0 : r) + __nonos_waitv_woken(slot);\n", "\tr = r < 0 ? 0 : r;\n"),
    ]),
    "waitv-gen-wake": ("futex_waitv_woken", "sys_tests", [
        (W, "\t__nonos_trap(MK_FUTEX_WAKE, (long)&waitv_gen, 0, 0, 0, 0, 0);\n", ""),
    ]),
    "waitv-index": ("futex_waitv_woken", "sys_tests", [(W, "!= seen[i]) return i;", "!= seen[i]) return 0;")]),
    "waitv-once": ("futex_waitv_shared_count", "sys_tests", [
        (W, "\t\tif (j == i) __atomic_fetch_add(", "\t\t__atomic_fetch_add("),
    ]),
    "waitv-far-time": ("futex_waitv_shared_count", "sys_tests", [(W, " || at->tv_sec > LONG_MAX / 2000", "")]),
    "waitv-cancel": ("futex_waitv_cancelled", "sys_tests", [
        (W, "__nonos_futex_wait_until(&waitv_gen, gen, until, 1)", "__nonos_futex_wait_until(&waitv_gen, gen, until, 0)"),
    ]),
    "waitv-gen": ("futex_waitv_gap_wake", "sys_tests", [
        (W, "\t__atomic_fetch_add(&waitv_gen, 1, __ATOMIC_SEQ_CST);\n", ""),
    ]),
    "waitv-slice": ("futex_waitv_exit_wake", "sys_tests", [
        (W, "\t\tlong until = __nonos_now_mono_ms() + CANCEL_SLICE_MS;\n\t\tif (deadline >= 0 && deadline <= until) {",
            "\t\tlong until = deadline;\n\t\tif (deadline >= 0) {"),
    ]),
    "waitv-last-look": ("futex_waitv_wake_at_deadline", "sys_tests", [
        (W, "\t\tif (r != -ETIMEDOUT) last = 0;\n", "\t\tif (last && r == -ETIMEDOUT) return r;\n\t\tlast = 0;\n"),
    ]),
    "waitv-watch": ("futex_waitv_races", "sys_tests", [
        (W, "\twatch(slot, nr, 1);\n", ""), (W, "\twatch(slot, nr, -1U);\n", ""),
    ]),
    "waitv-compare-last": (*ORDER, [(W, WATCH + GEN + SEEN + COMPARE, COMPARE + WATCH + GEN + SEEN)]),
    "waitv-seen-first": (*ORDER, [(W, WATCH + GEN + SEEN + COMPARE, WATCH + GEN + COMPARE + SEEN)]),
    "waitv-count-first": ("futex_waitv_count_first", "sys_tests", [
        (SYS, COUNT + TRAP + "\tr = (r < 0 ? 0 : r) + __nonos_waitv_woken(slot);\n",
              "\tlong told = __nonos_waitv_woken(slot);\n" + COUNT + TRAP + "\tr = (r < 0 ? 0 : r) + told;\n"),
    ]),
    "waitv-past-clamp": ("futex_waitv_times", "sys_tests", [(W, "(ms > 0 ? ms : 0)", "ms")]),
    "waitv-round-up": ("futex_waitv_times", "sys_tests", [
        (W, "(at->tv_nsec + 999999) / 1000000", "at->tv_nsec / 1000000"),
    ]),
    "waitv-gen-again": ("futex_waitv_other_wake", "sys_tests", [
        (W, "\t\tgen = __atomic_load_n(&waitv_gen, __ATOMIC_SEQ_CST);\n", ""),
    ]),
    "waitv-async-deferred": (*ASYNC, [(W, "\t__pthread_self()->cancelasync = 0;\n", "")]),
    "waitv-async-back": (*ASYNC, [(W, "\t__pthread_self()->cancelasync = async;\n", "")]),
    "waitv-testcancel": (*ASYNC, [(W, "\tif (async) pthread_testcancel();\n", "")]),
}

# Fixes ThreadSanitizer proves (run.sh): a race shows as a report.
WAITV_TSAN = {
    "waitv-watch-atomic": ("futex_waitv_races", "sys_tests", [
        (W, "__atomic_fetch_add(watch_of(slot[i]), by, __ATOMIC_SEQ_CST);", "*watch_of(slot[i]) += by;"),
        (W, "__atomic_load_n(watch_of(slot), __ATOMIC_SEQ_CST)", "*watch_of(slot)"),
    ]),
    "waitv-gen-atomic": ("futex_waitv_races", "sys_tests", [
        (W, "\t__atomic_fetch_add(&waitv_gen, 1, __ATOMIC_SEQ_CST);\n", "\twaitv_gen++;\n"),
        (W, "unsigned gen = __atomic_load_n(&waitv_gen, __ATOMIC_SEQ_CST);", "unsigned gen = waitv_gen;"),
    ]),
}
