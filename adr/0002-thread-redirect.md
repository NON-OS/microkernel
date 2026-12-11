# ADR 0002: a thread of a process redirected at its next return to user mode

**Status:** proposed, 2026-12-06, for review as a change to the kernel (CORE)
and to the trust path. Served on x86_64 and, since 2026-12-07, on
aarch64, with SME held across the handler; riscv64 answers ENOSYS.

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
`guest_stop::on_user_tick` on x86_64 and the EL0 IRQ and FIQ vectors on aarch64),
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
2. asks again that the process still has a handler and that it lies in the
   user half (op 0 stores no other, and the check costs one compare), and
   drops the mark, counted, when either fails;
3. saves the whole interrupted context, general registers, flags, program
   counter, stack pointer and FPU state, in the save slot of the thread in the
   kernel, never on the user stack, so nothing the handler writes reaches it;
4. returns to the handler of the process, with the stack pointer below the
   interrupted the red zone of one (128 bytes) and aligned to 16, and its first
   argument the id of the thread. Flags, code and stack segments are forced as
   `signal_regs::from_words` forces them. Every other register is zero.

**The handler entry.** On x86_64, rsp = ((rsp - 128) & !15) - 8: the red
zone skipped, then the alignment a function sees just after a `call`. The
slot at rsp is not written, as the kernel writes no user memory at the tick
(a fault there could not be taken in the interrupt path), so it holds
whatever the stack held. On aarch64 sp = (sp - 128) & !15 (AAPCS64 has no
red zone; the gap is spare) and x30 = 0 (`guest/regs.rs`, `enter_call`). So the handler never returns: it
calls op 2 or ends the thread, and the C library types it `fn(u32) -> !`.
A handler that returned anyway would jump to address 0 on aarch64, and on
x86_64 to the value of the stale slot, a word of its own stack: an address its own
process put there, never one the kernel chose. The handler address
is checked to be in the user half when set and again at delivery; whether
it is mapped and executable is the concern of the process, and a fault there
takes the ordinary user fault path, like any bad jump.

**No allocation at delivery.** The tick path cannot take the heap lock or
fail for want of memory, so op 1 makes the save slot of the thread, the context
and an FPU area, in the system call, and it stays until the thread ends
(`forget_thread`). Delivery only clears the mark and saves into that slot
(`process/redirect/slots.rs`); a mark found on a slot still holding an
unresumed context is dropped and counted. A kernel_proofs test runs the
tick and the resume slot steps under a counting allocator and asserts
they allocate nothing.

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

The first is taken: asynchronous cancellation is rare, and a capsule that
never asks for it then cannot be redirected by a thread of its own that has
been taken over. The C library asks once, by setting its handler (op 0,
which the gate refuses with EPERM without the bit), and on a refusal keeps
cancellation deferred (`userland/nonos_musl/overlay/src/nonos/cancel_async.c`).

**Who holds it.** The bit is never ambient (`FORBIDDEN_AMBIENT`). A capsule
holds it only by naming it in its signed manifest, an opt-in, and only when
its ceiling admits it; no profile or nsh login ceiling grants it. libc-test
is the one capsule that names it, in CAPSULE_DEV_OPTIONAL_CAPS, and the development image
alone grants it (`src/userspace/tool_capsules/dev_tools.rs`), so in a release
image the call answers EPERM to every caller and cancellation stays deferred.

## aarch64: SME held across the handler

aarch64 delivers from both EL0 tick vectors (`exceptions/handlers/irq.rs`,
`fiq.rs`), after the guest hook; riscv64 answers ENOSYS
(`process/redirect_absent.rs`). The aarch64 review found three things the
first design got wrong, and each is fixed in `arch/aarch64/fpu/held.rs`:

1. TPIDR2_EL0 is user-writable and per task. A tick can land between
   `smstop za` and the TPIDR2 clear of a lazy-save sequence, and a handler
   may write it, so op 2 restores the value of the thread: delivery reads it
   into the held context, the handler starts with 0 (the ZA of AAPCS64 off), and
   op 2 puts the kept value back.
2. Waiting for SME to go quiet would starve a thread that never leaves
   streaming mode or ZA, and asynchronous cancellation must reach it.
   Delivery runs the switch-out half (Z, P, ZA, ZT0 and SVCR into the
   the SME area of the task, SME shut), then swaps that the Box of the area into the held
   context (`SmeSlot::give`). The handler gets the held context previous
   area, or none, never loaded, so its first SME use finds one ready. A
   pointer moves, nothing is allocated or freed, and the tick path stays
   allocation-free.
3. Op 2 with the SME of the handler on does not end the thread with SIGILL: the
   the SME state of the handler is its own and is discarded (streaming mode and ZA
   left, SME closed, as a fresh image does, `sme_tpidr2::discard`), the kept
   area swaps back (`SmeSlot::take_back`), and the switch-in half puts back
   TPIDR2_EL0, the FP/SIMD registers, then the SME state over them. The
   the area of the handler waits in the held context until the next delivery or the
   the end of the thread, so op 2 frees nothing under the slot lock.

kernel_proofs holds the hand-over (`thread_redirect/arm/`): the area Box
moves out and comes back the same, with no allocation, and the source
keeps the order of each step. The proof-sme boot cell marks a thread mid-SME
through the redirect slots, patterns ZA, Z, P, ZT0 with SME2, SVCR,
TPIDR2_EL0, Q, FPSR and FPCR, checks the unit of the handler is clean, lets the
handler use SME and checks every byte after op 2
(`fpu/sme_redirect_thread_proof.rs`); it has not run under QEMU or on the
M5 yet. Signals the C library delivers itself need none of this. A
thread raises them inside an ordinary library call, whose caller has
already left streaming mode and made ZA dormant.

**The handler FPU.** On x86_64 the unit is made clean (an XRSTOR of an
area whose empty XSTATE_BV resets every component, then FCW 0x037F and MXCSR
0x1F80) after the interrupted state is kept, and `tick_enter` then FXSAVEs
it into the area the timer trampoline FXRSTORs on its way out, so the
trampoline restores the clean state, not the interrupted one. The kernel is
built soft-float, so nothing between changes the unit. On aarch64 the
kernel is built without FP and SIMD, the exception path saves and restores
none, and the FP state of the thread lives in its slot (`fpu/current.rs`), which
the clean step zeroes and loads, FPCR and FPSR 0 with it: the slot is what
the handler starts with.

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
