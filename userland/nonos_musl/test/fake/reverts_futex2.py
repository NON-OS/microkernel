"""The futex2 fixes of reverts.py: futex_wake, futex_wait and futex_requeue
(futex2.c), FUTEX_WAKE_OP (futex_wake_op.c) and their dispatch (sys.c), as
the exact text each changed."""

SYS = "src/nonos/sys.c"
FUTEX2_C = "src/nonos/futex2.c"
WAKE_OP = "src/nonos/futex_wake_op.c"

# name: (test, binary, [(file, fixed text, text before the fix)])
FUTEX2 = {
    "futex2-dispatch": ("zig_calls_routed", "sys_tests", [
        (SYS, "\tcase SYS_futex_wake:  return __nonos_futex2_wake((void *)a, b, c, d);\n", ""),
    ]),
    "futex2-flags": ("zig_calls_routed", "sys_tests", [
        (FUTEX2_C, "\tif (flags & ~(FUTEX2_SIZE_MASK | FUTEX2_NUMA | FUTEX2_PRIVATE)) return -EINVAL;\n", ""),
    ]),
    "futex2-size": ("zig_calls_routed", "sys_tests", [
        (FUTEX2_C, "\tif ((flags & FUTEX2_SIZE_MASK) != FUTEX2_SIZE_U32 || (flags & FUTEX2_NUMA)) return -EINVAL;\n", ""),
    ]),
    "futex2-mask": ("zig_calls_routed", "sys_tests", [
        (FUTEX2_C, "\tif (mask >> 32 || !mask || ((uintptr_t)uaddr & 3)) return -EINVAL;\n", ""),
    ]),
    "futex2-wait-dispatch": ("futex2_wait_checks", "sys_tests", [
        (SYS, "\tcase SYS_futex_wait:  return __nonos_futex2_wait((void *)a, b, c, d, (void *)e, f);\n", ""),
    ]),
    "futex2-wait-fit": ("futex2_wait_checks", "sys_tests", [
        (FUTEX2_C, "\tif (val >> 32 || mask >> 32) return -EINVAL;\n", ""),
    ]),
    "futex2-wait-clock": ("futex2_wait_checks", "sys_tests", [
        (FUTEX2_C, "\tif (at && clockid != CLOCK_REALTIME && clockid != CLOCK_MONOTONIC) return -EINVAL;\n", ""),
    ]),
    "futex2-wait-time": ("futex2_wait_checks", "sys_tests", [
        (FUTEX2_C, "\tif (at && (at->tv_sec < 0 || at->tv_nsec < 0 || at->tv_nsec >= 1000000000)) return -EINVAL;\n", ""),
    ]),
    "futex2-wait-mask": ("futex2_wait_checks", "sys_tests", [
        (FUTEX2_C, "\tif (!mask || ((uintptr_t)uaddr & 3)) return -EINVAL;\n\tint op", "\tint op"),
    ]),
    "futex2-wait-realtime": ("futex2_wait_checks", "sys_tests", [
        (FUTEX2_C, "(at && clockid == CLOCK_REALTIME ? FUTEX_CLOCK_REALTIME : 0)", "0"),
    ]),
    "futex2-wait-value": ("futex2_wait_woken", "sys_tests", [
        (FUTEX2_C, "return __nonos_do_futex(uaddr, op, (int)val, at, 0, -1);", "return __nonos_do_futex(uaddr, op, (int)val + 1, at, 0, -1);"),
    ]),
    "futex2-requeue-dispatch": ("futex2_requeue_checks", "sys_tests", [
        (SYS, "\tcase SYS_futex_requeue: return __nonos_futex2_requeue((void *)a, b, c, d);\n", ""),
    ]),
    "futex2-requeue-flags": ("futex2_requeue_checks", "sys_tests", [
        (FUTEX2_C, "\tif (flags || !v) return -EINVAL;\n", "\tif (!v) return -EINVAL;\n"),
    ]),
    "futex2-requeue-entry": ("futex2_requeue_checks", "sys_tests", [
        (FUTEX2_C, "\t\tif ((v[i].flags & FUTEX2_SIZE_MASK) != FUTEX2_SIZE_U32 || (v[i].flags & FUTEX2_NUMA)) return -EINVAL;\n", ""),
    ]),
    "futex2-requeue-reserved": ("futex2_requeue_checks", "sys_tests", [
        (FUTEX2_C, " || v[i].reserved) return -EINVAL;", ") return -EINVAL;"),
    ]),
    "futex2-requeue-fit": ("futex2_requeue_checks", "sys_tests", [
        (FUTEX2_C, "\t\tif (v[i].val >> 32 || (v[i].uaddr & 3)) return -EINVAL;\n", ""),
    ]),
    "futex2-requeue-counts": ("futex2_requeue_checks", "sys_tests", [
        (FUTEX2_C, "\tif (nr_wake < 0 || nr_requeue < 0) return -EINVAL;\n", ""),
    ]),
    "futex2-requeue-compare": ("futex2_requeue_checks", "sys_tests", [
        (FUTEX2_C, "\tif ((uint32_t)*word != (uint32_t)v[0].val) return -EAGAIN;\n", ""),
    ]),
    "futex2-requeue-wake": ("futex2_requeue_wakes", "sys_tests", [
        (FUTEX2_C, "\tlong r = __nonos_futex_wake(word, INT_MAX), most", "\tlong r = 0, most"),
    ]),
    "futex2-requeue-cap": ("futex2_requeue_capped", "sys_tests", [
        (FUTEX2_C, "\treturn r < most ? r : most;\n}", "\treturn r;\n}"),
    ]),
    "futex-wake-op-dispatch": ("futex_wake_op_values", "sys_tests", [
        (SYS, "\tcase FUTEX_WAKE_OP:\n\t\treturn __nonos_futex_wake_op(uaddr, val, (int)(long)to, uaddr2, val3);\n", ""),
    ]),
    "futex-wake-op-cmp-known": ("futex_wake_op_values", "sys_tests", [
        (WAKE_OP, "\tif (cmp > CMP_GE || !apply(", "\tif (!apply("),
    ]),
    "futex-wake-op-aligned": ("futex_wake_op_values", "sys_tests", [
        (WAKE_OP, "\tif ((uintptr_t)uaddr2 % sizeof(int)) return -EINVAL;\n", ""),
    ]),
    "futex-wake-op-shift": ("futex_wake_op_values", "sys_tests", [
        (WAKE_OP, "\tif (op & OPARG_SHIFT) arg = (int)(1u << (arg & 31));\n", ""),
    ]),
    "futex-wake-op-compared": ("futex_wake_op_wakes", "sys_tests", [
        (WAKE_OP, "\tif (passes(cmp, old, cmparg) && nr2 > 0)", "\tif (nr2 > 0)"),
    ]),
}
