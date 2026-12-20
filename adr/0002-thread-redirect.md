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

## Parts

- [The decision: the call, its operations and its refusals](0002-thread-redirect-decision.md)
- [aarch64, where a redirect is delivered, the tests and the consequences](0002-thread-redirect-delivery.md)
