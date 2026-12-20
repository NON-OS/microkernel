# NØNOS documentation: a kernel developer

The path for a person who changes the kernel: the boot handoff, memory,
the scheduler, capabilities, IPC and spawn. The kernel refuses a call with
EPERM when the caller does not hold its capability, and ends a native capsule that calls outside
its signed manifest with SIGSYS ([`src/syscall/contract/dispatch.rs:35`](../src/syscall/contract/dispatch.rs#L35 "dispatch"), [`src/syscall/contract/deny/verdict.rs:44`](../src/syscall/contract/deny/verdict.rs#L44 "verdict")).

1. [Architecture](overview/architecture.md) and
   [design principles](overview/design-principles.md).
2. [The 0.9.4 kernel](overview/kernel-0.9.4.md): the kernel as it stands on
   `main`, with what changed against 0.9.3.5.
3. [The kernel](kernel/README.md), [boot handoff](kernel/boot-handoff.md),
   [memory and paging](kernel/memory-and-paging.md),
   [scheduler and SMP](kernel/scheduler-and-smp.md) and
   [system calls](kernel/syscalls.md).
4. [Capabilities](kernel/capabilities.md), [object capabilities](kernel/object-capabilities.md), [IPC](kernel/ipc.md) and
   [processes and capsule spawn](kernel/processes-and-spawn.md).
5. [The kernel source map](internals/README.md): one page per module of
   `src/`, with its types and functions.
6. [Proving the kernel](overview/proving-the-kernel.md) and
   [tests and proofs](contributing/tests-and-proofs.md): what a change must
   keep green.
7. [Architectures](architectures/README.md) and [Build NØNOS](build/README.md).
