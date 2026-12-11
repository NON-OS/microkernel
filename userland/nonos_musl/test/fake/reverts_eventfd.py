"""The eventfd fixes of reverts.py: the counter (eventfd.c), its stat (fd.c),
its readiness (poll.c) and its dispatch (sys.c), as the exact text each
changed."""

FD = "src/nonos/fd.c"
POLL = "src/nonos/poll.c"
SYS = "src/nonos/sys.c"
EVENT = "src/nonos/eventfd.c"
COUNTS = ("eventfd_counts", "tests")
WAKES = ("eventfd_wakes", "tests")

# name: (test, binary, [(file, fixed text, text before the fix)])
EVENTFD = {
    "eventfd-flags": (*COUNTS, [
        (EVENT, "\tif (flags & ~(EFD_SEMAPHORE | EFD_NONBLOCK | EFD_CLOEXEC)) return -EINVAL;\n", ""),
    ]),
    "eventfd-initial": (*COUNTS, [(EVENT, "\to->ev_count = initial;\n", "")]),
    "eventfd-read-all": (*COUNTS, [(EVENT, "\to->ev_count -= got;\n", "\to->ev_count -= 1;\n")]),
    "eventfd-short-read": (*COUNTS, [(EVENT, "\tif (len < sizeof(uint64_t)) return -EINVAL;\n", "")]),
    "eventfd-short-write": (*COUNTS, [(EVENT, "\tif (len < sizeof add) return -EINVAL;\n", "")]),
    "eventfd-all-ones": (*COUNTS, [(EVENT, "\tif (add == UINT64_MAX) return -EINVAL;\n", "")]),
    "eventfd-overflow": (*COUNTS, [(EVENT, "\twhile (add > EV_MAX - o->ev_count) {", "\twhile (0) {")]),
    "eventfd-wait-nonblock": (*COUNTS, [(EVENT, "\tif (ofd_flags(o) & O_NONBLOCK) return -EAGAIN;\n", "")]),
    "eventfd-nonblock": (*COUNTS, [
        (EVENT, "o->flags = O_RDWR | (flags & EFD_NONBLOCK ? O_NONBLOCK : 0);", "o->flags = O_RDWR | O_NONBLOCK;"),
    ]),
    "eventfd-stat": (*COUNTS, [
        (FD, "\tcase K_TIMER: case K_EPOLL: case K_EVENT:\n", "\tcase K_TIMER: case K_EPOLL:\n"),
    ]),
    "eventfd-semaphore": ("eventfd_semaphore", "tests", [
        (EVENT, "\to->ev_sem = !!(flags & EFD_SEMAPHORE);\n", ""),
    ]),
    "eventfd-wake-reader": (*WAKES, [(EVENT, "\tpthread_cond_broadcast(&event_c);\n", "")]),
    "eventfd-wake-poll": (*WAKES, [(EVENT, "\t__nonos_ready_changed();\n", "")]),
    "eventfd-poll-in": (*WAKES, [(EVENT, "(count ? POLLIN : 0)", "POLLIN")]),
    "eventfd-poll-out": (*WAKES, [(EVENT, "(count < EV_MAX ? POLLOUT : 0)", "POLLOUT")]),
    "eventfd-poll-kind": (*WAKES, [(POLL, " rev = __nonos_event_ready(o);", "")]),
    "eventfd-routed": ("eventfd_routed", "sys_tests", [
        (SYS, "__nonos_epoll_syscall, __nonos_event_syscall, ", "__nonos_epoll_syscall, "),
    ]),
    "eventfd-legacy": ("eventfd_routed", "sys_tests", [
        (EVENT, "\tcase SYS_eventfd:  return ev_create(a, 0);\n", ""),
    ]),
    "eventfd-legacy-flags": (*COUNTS, [(EVENT, "return ev_create(a, 0);", "return ev_create(a, b);")]),
}
