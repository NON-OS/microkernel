# ADR 0002: delivery, tests and consequences

Part of [ADR 0002](0002-thread-redirect.md): how aarch64 holds SME across the
handler, where a redirect is delivered and where not, the tests, and the
consequences.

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
  `job_decide.rs` is), each refusal in the table of the [decision](0002-thread-redirect-decision.md) a test, and Kani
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
