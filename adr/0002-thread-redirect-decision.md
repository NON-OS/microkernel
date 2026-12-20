# ADR 0002: the decision

Part of [ADR 0002](0002-thread-redirect.md): the system call
`MkThreadRedirect`, its three operations and how each is refused.

## Decision

One system call, `MkThreadRedirect` (`MTRD`), with three operations, on the
pattern of the [context](0002-thread-redirect.md#context).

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
