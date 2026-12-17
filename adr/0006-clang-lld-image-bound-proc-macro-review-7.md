# ADR 0006, extended: the seventh security review of the proc macro record

Part of the [proc macro](0006-clang-lld-image-bound-proc-macro.md) page,
status proposed.

The seventh review read the record, as revised after the
[sixth](0006-clang-lld-image-bound-proc-macro-review-6.md), against the
kernel and the drive code. It found every cited line as the pages state
it, and the bounds and the lock order of the start sound. It accepted the
record with conditions: a macro could still outlive rustc-test, a
flagging raced the making of threads, and the queue of init shared a
lock with the trap.

## Findings

| Finding | Response |
|---|---|
| F1, major: a macro that resumes on a context the kernel refuses, a stack pointer of 0, is marked failed and terminated, which no teardown follows; its threads keep their caps past the tool and its record stays | `mark_failed` sets the ending flag of its group and stores no dead state; init tears the group down; the rule flags the group of a listed child already terminated; a booted step with a leader at stack pointer 0, a spinning thread and a thread maker ([children](0006-clang-lld-image-bound-tool-children.md), [tests](0006-clang-lld-image-bound-proc-macro-tests.md)) |
| F2, medium: a member on another CPU makes a thread after its group is listed | the flag goes on the leader first, and `spawn_thread_parked` reads it after the insert, beside `parent_ended`; a model order and a proof row |
| F3, medium: a queue pushed from the switch and the trap and drained by init deadlocks a CPU on its lock | no queue: init scans the table for flagged records, and an atomic count raises its priority |
| F4, minor: a local build reaches `MkDevGrant` with any valid token, and `MkProcStat` shows every pid | the kernel refuses a local build `MkDevGrant` and answers its `MkProcStat` for its own group alone (main page); a booted step |
| F5, minor: with bit 11 the caps are those asked up to the ceiling, FileSystem among them, so `0x19` was the choice of rustc-test | bit 11 takes FileSystem out in the kernel; a macro asking `0x59` gets `0x19` |
| F6, minor: a flagged record keeps the pid of the tool as its parent after that pid is used again | one flagged for a dead parent takes parent 0, which `kill.rs:42` takes as no parent; one flagged by its own `mark_failed` keeps its live parent, so rustc-test still ends and waits on it |

F6 reverses the answer to F6 of the sixth review: a parent of 0, shared by
the processes made before the first, names none of them as a parent, and
init ends a flagged record by the record, not by its parent.

A second check found these closed, and asked that pid 1 and kernel
threads, which `mark_failed` also reaches, keep the behaviour of today,
since a flagged init could end nothing, and that a booted step cover the
answer of `MkProcStat`. Both are on the pages.
