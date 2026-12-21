"""The real-time signal fixes of reverts_thread_sig.py: a send of one to
another thread let through and queued in the table (rt_queue.c), each one
delivered once, the bound, the queue of a raised one, and an entry cleared
for its next thread (adr/0007-thread-signals-realtime.md), as the exact
text each changed."""

SYS = "src/nonos/sys.c"
SIG = "src/nonos/sig.c"
CALLS = "src/nonos/sig_calls.h"
QUEUE = "src/nonos/sig_queue.h"
TABLE = "src/nonos/threads.c"
RTQ = "src/nonos/rt_queue.c"


def case(name):
    return ("thread_rt_" + name, "sys_tests")


# name: (test, binary, [(file, fixed text, text before the fix)])
RT_REVERTS = {
    "rt-send": (*case("each_queued"), [
        (SYS, "\tif ((sig >= 32 && sig < RT_FIRST) || sig == SIGKILL) return -ENOSYS;\n",
              "\tif (sig >= 32 || sig == SIGKILL) return -ENOSYS;\n"),
    ]),
    "rt-queued": (*case("each_queued"), [
        (TABLE, "sig >= RT_FIRST ? __nonos_rt_queue(i, sig) : 0;", "0;"),
    ]),
    "rt-each-once": (*case("each_queued"), [
        (SIG, "\t\tif (sig < RT_FIRST || rt_take(sig)) deliver(sig);\n", "\t\tdeliver(sig);\n"),
    ]),
    "rt-more-queued": (*case("each_queued"), [(RTQ, "return seen > 1 ? 2 : seen;", "return seen ? 1 : 0;")]),
    "rt-bound": (*case("bounded"), [(RTQ, ">= RT_QUEUE_MAX) return -EAGAIN;", ">= 255) return -EAGAIN;")]),
    "rt-raised": (*case("raised_and_sent"), [
        (CALLS, "\tif (sig >= RT_FIRST && rt_raise(sig)) return -EAGAIN;\n", ""),
    ]),
    "rt-raised-then-sent": (*case("raised_and_sent"), [
        (QUEUE, "\t\tif (*n || slot >= 0) pending |= BIT(sig);\n", "\t\tif (*n) pending |= BIT(sig);\n"),
    ]),
    "rt-entry-cleared": (*case("entry_fresh"), [(TABLE, "\t\t\t__nonos_rt_clear(i);\n", "")]),
}

# The race ThreadSanitizer reports once the fix is out: a sender adding to
# the count the target takes from outside the lock.
RT_TSAN = {
    "rt-queue-atomic": (*case("senders"), [
        (RTQ, "\t__atomic_fetch_add(n, 1, __ATOMIC_RELEASE);\n", "\t++*n;\n"),
    ]),
}
