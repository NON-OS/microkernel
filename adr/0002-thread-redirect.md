# ADR 0002: a thread of a process redirected at its next return to user mode

**Status:** proposed, 2026-12-06, for review by the kernel owner (CORE) and the
release lead, as trust path.

## Context

`pthread_cancel` with `PTHREAD_CANCEL_ASYNCHRONOUS` must stop a thread that
never calls the library: libc-test `functional/pthread_cancel` spins in
`for (;;);` and waits for it. The C library cannot do that alone. It delivers
what a thread raises at itself, and wakes a thread asleep in a futex wait
(`userland/nonos_musl/overlay/src/nonos/sig.c`, `sys.c`), but nothing in user
mode can move a thread that is computing.

The kernel already redirects a thread at its next return to user mode, for
Linux guests only: `MkForeignInterrupt` marks the guest (`src/process/foreign/interrupt/marks.rs`),
the timer return of that thread takes the mark (`interrupt/tick.rs`, through
`guest_stop::on_user_tick` on x86_64 and `foreign::on_user_tick` on aarch64),
saves the interrupted registers in the kernel and rewrites the frame it
returns through (`arch/*/guest/tick_frame.rs`, `tick_enter`). The supervisor
chooses where the guest goes. A native process has no such call.

## Decision

One system call, `MkThreadRedirect` (`MTRD`), with three operations, on the
pattern above.

| op | a1, a2 | What it does | Refused |
|---|---|---|---|
| 0, set | handler, 0 | Records the one handler address of the calling process, for every thread of it. 0 clears it. | an address outside the user half (`start_in_user_half`): EINVAL |
| 1, redirect | tid, 0 | Marks thread `tid` of the process of the caller. | `tid` wider than 32 bits: EINVAL; no such thread, or one of another process: ESRCH; the caller itself: EINVAL (it calls its handler itself); a Linux guest: EPERM; no handler set: EINVAL; a thread already marked: no change, 0 |
| 2, resume | 0, 0 | Returns the calling thread to the registers saved when it was redirected. Does not return. | nothing saved: EINVAL |

At the next timer return of the marked thread to user mode, the kernel:

1. takes the mark (one load when no thread is marked, as `marks.rs` does);
2. saves the whole interrupted context, general registers, flags, program
   counter, stack pointer and FPU state, in the control block of the thread, never
   on the user stack, so nothing the handler writes reaches it;
3. returns to the handler of the process, with the stack pointer below the
   interrupted the red zone of one (128 bytes) and aligned to 16, and its first
   argument the id of the thread. Flags, code and stack segments are forced as
   `signal_regs::from_words` forces them.

A second mark while the first is being handled waits until op 2 or the
the end of thread. op 2 restores exactly what was saved; the handler cannot change
it, so a redirected thread resumes as it was or not at all. For a
cancellation the handler never resumes: it runs the cancellation (musl
`__cancel`, which unwinds the cleanup handlers and ends the thread).

The handler address is the one set beforehand, never one passed with the
mark, so a thread can only be sent where its own process chose.

**The right.** The call needs a capability the manifest grants of the capsule.
Two ways:

- a new bit, `ThreadRedirect` (bit 50, the next free one), held by capsules
  that cancel threads asynchronously; every capability mirror changes with it
  (`abi/caps.toml`, `formal/Formal/Data/CapBits.lean`, the userland tables
  `scripts/check_userland_caps.py` holds);
- or `can_ipc()`, as `MkThreadSpawn` is gated: a process that may start a
  thread may redirect one of its own.

The first is proposed: asynchronous cancellation is rare, and a capsule that
never asks for it then cannot be redirected by a thread of its own that has
been taken over. The C library asks first (`MkCapCheck`) and, without the
bit, keeps cancellation deferred.

## SME on aarch64

A redirect interrupts code that may be in streaming mode or hold ZA. The
saved context then includes SVCR, and while SVCR.SM is set the streaming
Z, P and FFR registers, and while SVCR.ZA is set ZA and, with SME2, ZT0.
The handler starts with both off, as AAPCS64 asks at a public call, and op
2 restores both, entering streaming mode before the Z registers are loaded
back, since entering it zeroes them. A thread whose state cannot be saved
is not redirected: the mark stays until it can be, or the thread ends.
Signals the C library delivers itself need none of this. A thread raises
them inside an ordinary library call, whose caller has already left
streaming mode and made ZA dormant.

## Where it is delivered, and where not

Only at a return from the timer interrupt to user mode, where the frame and
FPU area are already in hand. A thread inside a system call is redirected
when it next takes a tick in user mode; a thread asleep in a futex wait is
woken by the library and acts on the cancel itself. On x86_64 the mark is
also followed by a reschedule IPI to the CPU of the thread, as `stop_elsewhere`
sends one, so a thread on another CPU is reached within a tick.

## Tests

- `userland/kernel_proofs`: the decision as a host function (`decide`, as
  `job_decide.rs` is), each refusal in the table above a test, and Kani
  harnesses for the tid and op decoding.
- A fuzz target over the three arguments of the call (`kernel_proofs/fuzz`,
  `thread_redirect`), in `fuzz/targets.json`.
- The C library `pthread_cancel` test on a booted image, with the
  `for (;;);` case.

## Consequences

The kernel gains a delivery path of its own for native threads: a mark, a
saved context per thread, and the timer-return hook it shares with the guest
path. The system call surface grows by one, and if the bit is taken, the
capability table by one.
