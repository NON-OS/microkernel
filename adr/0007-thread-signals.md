# ADR 0007: a signal sent to another thread of the process

**Status:** accepted, 2026-12-20, after three reviews, as a change to the C
library. Nothing in the kernel changes, and the thread
redirect of [ADR 0002](0002-thread-redirect.md) stays the path of an
asynchronous cancel alone. This is a first step: what it does not serve is
named below and stays as it is today.

## Context

`pthread_kill`, `tgkill` and `tkill` to another thread of the process answer
ENOSYS ([`sys.c:525`](../userland/nonos_musl/overlay/src/nonos/sys.c#L525 "return -ENOSYS")).
The library delivers only what a thread raises at itself, with the action, mask
and alternate stack it keeps ([`sig.c:67`](../userland/nonos_musl/overlay/src/nonos/sig.c#L67 "deliver")).
libc-test `regression/raise-race` sends to a second thread in a loop and times
out on NONOS. The mask and pending set are thread locals
([`sig.c:32`](../userland/nonos_musl/overlay/src/nonos/sig.c#L32 "mask, pending")).

## Decision

**One word per thread, by exact id.** The thread table
([`sys.c:397`](../userland/nonos_musl/overlay/src/nonos/sys.c#L397 "threads"))
gains `incoming`, the signals sent to that thread and not yet taken. Its lock
becomes one that always locks, as the map lock does, since the LOCK of musl stops
locking once the last but one thread leaves
([`map_lock.c:4`](../userland/nonos_musl/overlay/src/nonos/map_lock.c#L4 "need_locks")).

- The main thread has an entry from library start.
- `__clone` reserves a free entry, with `incoming` zero and a new generation,
  before it starts the thread, and fails with EAGAIN before starting it when
  none is free; the parent writes the id only if the generation still
  matches, and the child writes its index into a thread local that starts at
  -1, meaning none, so a child takes nothing until it has its own.
- A thread frees its entry under the lock in `__nonos_exit_thread`, before its
  tid word is cleared, and in `__unmapself` before the unmap, so every way out
  is covered; `exit_group` frees the entries of the threads it ends.
- A send finds the entry by id and ORs in its bit under the lock; no entry is
  ESRCH. The kernel pid check of today is not used, as it reuses ids across
  processes.

**Deferred while the library holds its own locks.** A thread local depth counts
every library entry (`__nonos_syscall`, `__nonos_spawn` and the other direct
entries) and every lock of the library under `src/nonos` (the table lock, the
map lock, the descriptor and pipe locks), but not the LOCK of musl, which musl
holds around user callbacks such as `pthread_atfork` handlers. It is touched only
after the thread pointer exists
([`sys.c:746`](../userland/nonos_musl/overlay/src/nonos/sys.c#L746 "__nonos_syscall")).
An interruptible wait needs depth 1, so it is never reached with a library
lock held.

**Taken at depth 0, run at depth 0.** When depth falls to 0 on the way out of
the outermost entry, the thread moves `incoming` into `pending` with one atomic
exchange and runs `deliver_pending`. Reading the due set and setting the mask
run with depth raised; depth is 0 only around the call of the handler, saved and
put back. Signals raised at the thread itself
([`sig_calls.h:34`](../userland/nonos_musl/overlay/src/nonos/sig_calls.h#L34 "__nonos_raise_self"))
take the same path. No handler runs from the redirect handler.
`sigpending` reports `pending` with `incoming`.

**Masks at start.** A new thread starts with every blockable signal blocked,
until its first `rt_sigprocmask`, by which musl gives it the mask of its
creator. The main thread starts with none blocked, as today.

**A fatal action is taken by the target.** A signal whose default ends the
process goes into `incoming` like any other: blocked, it waits; taken, `deliver`
runs the exit of the process in the target, as for a signal it raised itself.
That exit keeps its limit: the kernel lets a thread end only threads it started
([`sys.c:427`](../userland/nonos_musl/overlay/src/nonos/sys.c#L427 "exit_group")).
No send exits in the sender. SIGKILL to another thread stays ENOSYS, as the
library cannot end every thread, and SIGSTOP is EPERM, as no stopped state exists.

**EINTR, for two waits only.** A futex wait (FUTEX_WAIT, FUTEX_WAIT_BITSET and
futex2 `futex_wait` reaching `__nonos_syscall` at depth 1, those of musl as well
as of the program, as on Linux, where musl loops on EINTR but in `sem_wait`
under a handler without SA_RESTART) and `nanosleep` and
`clock_nanosleep` end when a send leaves an unblocked signal with a handler in
`incoming`: the send wakes the futex wait through the waiting slot of the target, at
once or within one slice, as the wait looks at `incoming` after it takes its slot,
as a SIGCANCEL does ([`sys.c:247`](../userland/nonos_musl/overlay/src/nonos/sys.c#L247 "cancel_wake")),
and a sleep looks at `incoming` each `CANCEL_SLICE_MS` slice. The call then
returns EINTR at depth 1, the signal runs at depth 0, and a sleep gives the time
left. Neither restarts, which a futex wait may do and a sleep must not. The waits
of the library itself, deeper than depth 1, `futex_lock_pi`, `futex_waitv` and
every wait under `__nonos_spawn` are never interrupted.

**Not served yet, as today.** These still end only on their own: pipe and
eventfd reads and writes, `fcntl` record and `flock` waits, `poll`, `select` and
`epoll` waits, socket calls, `waitpid`, a vfs or service IPC call
([`svc.c:21`](../userland/nonos_musl/overlay/src/nonos/svc.c#L21 "MK_IPC_CALL"))
and a console read. Their signal is taken when they return. `rt_sigtimedwait`,
`rt_sigsuspend` and the masks of `ppoll`, `pselect6` and `epoll_pwait` stay as
now. Real-time signals other than SIGCANCEL stay ENOSYS, SIGSYNCCALL with them,
so `membarrier` with `PRIVATE_EXPEDITED` is not served. The SDK system call
table lists each.

**What a handler is told.** `si_code` SI_TKILL, `si_pid` the process, `si_uid`
1000, and a `ucontext_t` that is zero, kept in a thread local: the interrupted
registers are not the library's to give.

## What does not change

No capability, manifest, kernel call or kernel memory operation, and no new use
of `MkThreadRedirect`, which still marks a thread only for SIGCANCEL
([`cancel_async.c:59`](../userland/nonos_musl/overlay/src/nonos/cancel_async.c#L59 "__nonos_cancel_async")).
A signal reaches only a thread of the same process.

## Tests

In `userland/nonos_musl/test/fake`, each with a planted revert: the handler runs
in the target, not the sender; the main thread is a target; a blocked signal
waits for its unblock and shows in `sigpending`; a send while the target holds a
library lock or sits in a pipe read runs after it, with no EINTR;
`pthread_mutex_lock` and `pthread_cond_wait` never fail with EINTR, and
`sem_wait` does only under a handler without SA_RESTART; a futex wait and a sleep end with EINTR and a sleep
gives the time left; an ignored signal ends no wait; a child takes nothing before
its first mask; four senders lose nothing and the target sees each signal once
(ThreadSanitizer); a thread that ended is ESRCH; a full table fails the clone
before the thread runs. On a booted image, libc-test `regression/raise-race`.
