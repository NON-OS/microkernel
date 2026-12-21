# ADR 0007: real-time signals between threads

**Status:** accepted, 2026-12-21, as an amendment of
[ADR 0007](0007-thread-signals.md); built, not yet confirmed by a booted run.
It changes the C library alone: no kernel call, capability or kernel memory
operation, as for the rest of ADR 0007.

## Context

ADR 0007 left every real-time signal to another thread ENOSYS. POSIX requires
SIGRTMIN to SIGRTMAX, and Go, Java and code built against glibc send them
between threads. A word of bits per thread holds a signal once, where a
real-time signal is queued: two sends are two deliveries.

## Decision

**The range.** Signals 35 to 64, from the SIGRTMIN of musl, which keeps 32 to
34 for itself: SIGTIMER, SIGCANCEL and SIGSYNCCALL. Those three stay as ADR
0007 leaves them ([`threads.h:14`](../userland/nonos_musl/overlay/src/nonos/threads.h#L14 "RT_FIRST"),
[`sys.c:527`](../userland/nonos_musl/overlay/src/nonos/sys.c#L527 "RT_FIRST")).

**Queued, with a bound.** Each entry of the thread table keeps a count of each
real-time signal sent to it and not yet delivered; a send adds one under the
table lock and still sets the bit of ADR 0007, which now says only that there
is a count to look at. Past 32 of one signal, `_POSIX_SIGQUEUE_MAX`, the send
is EAGAIN, as Linux answers a full queue
([`rt_queue.c:19`](../userland/nonos_musl/overlay/src/nonos/rt_queue.c#L19 "__nonos_rt_queue")).
A signal a thread raises at itself queues the same way, in a count of its
own, with the same bound. A new thread starts with every count at zero.

**Each delivered once.** Delivery takes one from the counts, those raised first,
and leaves the bit pending while more are queued, so a send the target takes
late is delivered once, never twice and never lost
([`sig_queue.h:14`](../userland/nonos_musl/overlay/src/nonos/sig_queue.h#L14 "rt_take")).

**The order.** The standard signals first, then the real-time ones, lowest
number first, as Linux delivers them
([`sig.c:110`](../userland/nonos_musl/overlay/src/nonos/sig.c#L110 "deliver_pending")).

## What does not change

What a handler is told, the masks, the waits a send ends and the ones it does
not, a fatal default going to the main thread: all as ADR 0007 says. A signal
still reaches only a thread of the same process. `rt_sigqueueinfo` and the
value of `sigqueue` stay unserved.

## Tests

In `userland/nonos_musl/test/fake`, each with a planted revert
([`reverts_rt.py`](../userland/nonos_musl/test/fake/reverts_rt.py)): five sends
to a blocked thread are five deliveries; 32 are queued and the next is EAGAIN;
the standard signal runs first, then the real-time ones by number; 32 raised
and 2 sent are 34 deliveries; a thread that ends with sends queued leaves none
to the next thread of its entry; four senders lose none, under
ThreadSanitizer. On a booted image, libc-test `regression/raise-race` gets its
100 sends through, and still fails, as its handler calls `fork`.
