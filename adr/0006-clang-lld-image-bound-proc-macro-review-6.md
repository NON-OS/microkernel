# ADR 0006, extended: the sixth security review of the proc macro record

Part of the [proc macro](0006-clang-lld-image-bound-proc-macro.md) page,
status proposed.

The sixth review checked the record, as revised after the
[fifth](0006-clang-lld-image-bound-proc-macro-review-5.md), against the
kernel and the pinned source. It found the rule on threads, the reach of
IPC and the record route closed, and accepted the record with conditions:
the backstop for ends that run no teardown could not be built as written,
and three bounds were not held where they are spent.

## Findings

| Finding | Response |
|---|---|
| F1, major: a flagged child cannot end itself at its next switch: a user resume on x86_64 is an `iretq` from the scheduler stack, riscv64 has no path back into the kernel there, and a blocked child sleeps while its threads run on `is_dead` answers true for a flagged record on one CPU and many, so every path that resumes a process refuses it; every member of the group of the child is flagged and woken by `wake_process`; the teardown is queued to the loop of init, a process context, never the trap; a proof row and a booted step with a child in a futex and a thread that spins ([children](0006-clang-lld-image-bound-tool-children.md)) |
| F2, medium: a failed resume of x86_64 marks a record failed at three sites | the flagging is in `mark_failed` itself, after `live_to` lets the state lock go, taking the table then the state; a tool marked failed has its own group, threads included, ended there |
| F3, medium: the cap on the streams of rustc is not held at the fd, as they are files read back whole | each is a pipe drained by a thread of rustc-test that keeps the cap and fails the compile past it ([bounds](0006-clang-lld-image-bound-proc-macro-bounds.md)) |
| F4, medium: token trees from macros, expansions and their time have no cap per compile | 67 108 864 trees, 262 144 expansions and 3600 s of expansion per compile, each with a test |
| F5, minor: "a live parent" is not defined | neither a zombie nor terminated, read under the state lock of the parent after the insert |
| F6, minor: a flagged child keeps its parent | it does: it never runs to read it, is not retained, and the job of init ends it by its record, not by its parent or pid |
| F7, minor: "the parent is never a thread" is not cited | `own_process` of the start and the ForeignExec gate of `MkForeignSpawn`, with a proof row that a tool asking it gets EPERM |

## The check of the responses

A check of these responses against the kernel found the flag tested only
by the switch, while a spinning thread is resumed by the tick, the
preemptive switch and the yields with no switch; `teardown` returning at
once for the terminated record of a tool marked failed; 0 shared as the
parent of every process made before the first; no priority raised for the
new job of init; and no order for the two state locks of the install.
Each is answered on the [children](0006-clang-lld-image-bound-tool-children.md)
page: the flag is read by `is_dead`, the job tears down the other members
of such a tool, which are not terminated, the parent is left as it is,
the job raises the priority of init as queued starts do, and the install
lets the lock of the parent go before it takes that of the child.

A second check found these closed. It noted that the terminated record of
a tool marked failed stays in the table, as it does today for any record
marked failed; this design leaves that as it is.
