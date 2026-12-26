# ADR 0007: a signal sent to another thread of the process

**Status:** accepted, 2026-12-20, after three reviews, as a change to the C
library; built, not yet confirmed by a booted run. Nothing in the kernel changes, and the thread
redirect of [ADR 0002](0002-thread-redirect.md) stays the path of an
asynchronous cancel alone. This is a first step: what it does not serve is
named below and stays as it is today.

## Context

`pthread_kill`, `tgkill` and `tkill` to another thread of the process answered
ENOSYS. The library delivered only what a thread raises at itself, with the
action, mask and alternate stack it keeps ([`sig.c:69`](../userland/nonos_musl/overlay/src/nonos/sig.c#L69 "deliver")).
libc-test `regression/raise-race` sends to a second thread in a loop and times
out on NONOS. The mask and pending set are thread locals
([`sig.c:33`](../userland/nonos_musl/overlay/src/nonos/sig.c#L33 "mask, pending")).

## Decision

**One word per thread, by exact id.** The thread table moves out of `sys.c`
and gains `incoming`, the signals sent to that thread and not yet taken
([`threads.c:23`](../userland/nonos_musl/overlay/src/nonos/threads.c#L23 "incoming")).
Its lock is one that always locks, as the map lock does, since the LOCK of musl stops
locking once the last but one thread leaves
([`map_lock.c:4`](../userland/nonos_musl/overlay/src/nonos/map_lock.c#L4 "need_locks")).

- The main thread has entry 0 from library start; once freed it is not made
  again, so a thread later given its id is not taken for it.
- `__clone` reserves one of 4096 entries, `incoming` zero and a new
  generation, before it starts the thread; with none free the thread starts
  with no entry, as with the table of before. The parent writes the id only
  if the generation still matches; a child finds its entry by id.
- A thread frees its entry under the lock in `__nonos_exit_thread`, before its
  tid word is cleared, and in `__unmapself` before the unmap; `exit_group`
  frees its own and those of the threads it ends.
- A send finds the entry by id and ORs in its bit under the lock; no entry is
  ESRCH. The kernel pid check of today is not used, as it reuses ids across
  processes.

**Deferred while the library holds its own locks.** A thread local depth counts
every library entry: `__nonos_syscall`, and `__nonos_spawn` and the stand-in
names of getaddrinfo, called from outside it. Every lock of the library under
`src/nonos` (the table lock, the map lock, the descriptor and pipe locks) is
taken inside an entry, or on the way out of a thread, where nothing is
taken. The LOCK of musl is not counted, as musl holds it
around user callbacks such as `pthread_atfork` handlers. Depth is touched only
after the thread pointer exists
([`userland/nonos_musl/overlay/src/nonos/sys.c:755`](../userland/nonos_musl/overlay/src/nonos/sys.c#L755 "__nonos_syscall")).
An interruptible wait needs depth 1, so it is never reached with a library
lock held.

**Taken at depth 0, run at depth 0.** As the outermost entry begins and as it
returns, the thread moves `incoming` into `pending` with one atomic exchange
and runs `deliver_pending`, so a signal sent while it ran its own code runs
before the call, as on Linux. Reading the due set and setting the mask
run with depth raised; depth is 0 only around the call of the handler, saved and
put back. Signals raised at the thread itself
([`sig_calls.h:34`](../userland/nonos_musl/overlay/src/nonos/sig_calls.h#L34 "__nonos_raise_self"))
take the same path. No handler runs from the redirect handler.
`sigpending` reports `pending` with `incoming`.

**Masks at start.** A new thread takes nothing until its first
`rt_sigprocmask`, by which musl gives it the mask of its creator; until then
a signal sent to it waits. The main thread takes from library start.

**A fatal action goes to the main thread.** A signal whose default ends the
process goes into the `incoming` of the main thread, which started the threads
its exit can end: blocked there, it waits; taken, `deliver` runs that exit.
That exit keeps its limit: the kernel lets a thread end only threads it started
([`sys.c:428-433`](../userland/nonos_musl/overlay/src/nonos/sys.c#L428-L433 "exit_group")).
No send exits in the sender. SIGKILL to another thread stays ENOSYS, as the
library cannot end every thread, and SIGSTOP is EPERM, as no stopped state exists.

**EINTR, for a futex wait and a sleep.** A futex wait (FUTEX_WAIT, FUTEX_WAIT_BITSET and
futex2 `futex_wait` reaching `__nonos_syscall` at depth 1, those of musl as well
as of the program) and `nanosleep` and `clock_nanosleep` end when a send
leaves an unblocked signal that is not ignored in `incoming`, a fatal default
included. The send wakes the futex wait through the waiting slot of the
target ([`sys.c:266`](../userland/nonos_musl/overlay/src/nonos/sys.c#L266 "cancel_wake"))
without counting a wake, so a wait it does not end sleeps on; a wake counted
as well ends the wait with 0, as on Linux. A sleep looks at `incoming` each
`CANCEL_SLICE_MS` slice. The call returns EINTR at depth 1, the signal runs at
depth 0, and a sleep gives the time left. Neither restarts, whatever
SA_RESTART says; musl loops on EINTR but in `sem_wait`, once any handler
without SA_RESTART was installed. The waits
of the library itself, deeper than depth 1, `futex_lock_pi`, `futex_waitv` and
every wait under `__nonos_spawn` are never interrupted.

**Not served yet, as today.** These still end only on their own: eventfd
reads and writes, `fcntl` record and `flock` waits, `epoll` waits, network
socket calls, `waitpid`, a vfs or service IPC call
([`svc.c:21`](../userland/nonos_musl/overlay/src/nonos/svc.c#L21 "MK_IPC_CALL"))
and a console read. Their signal is taken when they return. A pipe or Unix socketpair read or write, `poll` and `select` have since been served: their wait looks each slice and ends with EINTR (`sig_wait.c`), a pipe read or write going on when the handler has SA_RESTART, as on Linux. `rt_sigtimedwait`,
`rt_sigsuspend` and the masks of `ppoll`, `pselect6` and `epoll_pwait` stay as
now. Real-time signals queue ([amendment](0007-thread-signals-realtime.md)); SIGSYNCCALL stays ENOSYS,
so `membarrier` with `PRIVATE_EXPEDITED` is not served. The SDK system call
table lists each.

**What a handler is told.** `si_code` SI_TKILL, `si_pid` the process, `si_uid`
1000, and a `ucontext_t` that is zero, on the stack of the delivery: the
interrupted registers are not for the library to give.

## What does not change

No capability, manifest, kernel call or kernel memory operation, and no new use
of `MkThreadRedirect`, which still marks a thread only for SIGCANCEL
([`cancel_async.c:59`](../userland/nonos_musl/overlay/src/nonos/cancel_async.c#L59 "__nonos_cancel_async")).
A signal reaches only a thread of the same process.

## Tests

In `userland/nonos_musl/test/fake`, each with a planted revert: the handler runs
in the target, not the sender; the main thread is a target; a blocked signal
waits for its unblock and shows in `sigpending`, before the first mask too; a
send while the target is in a nested library entry runs as the outermost
returns, and one while it runs its own code before its next call; a fatal
default goes to the main thread; a handler runs outside the library, so a sleep in it ends with
EINTR; a futex wait and a sleep end with EINTR and a sleep gives the time
left; an ignored or blocked signal ends no wait; a child takes nothing before
its first mask; four senders lose nothing (ThreadSanitizer); a thread that
ended is ESRCH; a full table refuses, a late name is dropped and a failed
clone frees its entry; the exit of a detached thread frees its entry before
the unmap. On a booted image: libc-test `regression/raise-race`, and the
pthread tests for `pthread_mutex_lock` and `pthread_cond_wait`, which musl
keeps from EINTR.
