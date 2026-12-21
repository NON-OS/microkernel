# Job control: the call

`MkJob` as a caller sees it: its arguments, its answers and who may make
it. How a stop works is on [job control](job-control-stop.md).

## The call

One number, `MkJob` (tag `MJOB`, [`src/syscall/numbers/defs.rs:51`](../../src/syscall/numbers/defs.rs#L51 "MkJob")), with two
arguments, read by `decode` ([`src/syscall/microkernel/job_decide.rs:76-84`](../../src/syscall/microkernel/job_decide.rs#L76-L84 "decode")):

| Argument | Meaning |
|---|---|
| `pid` | the child to act on; wider than 32 bits is `ERRNO_INVAL` ([`src/syscall/microkernel/job_decide.rs:77`](../../src/syscall/microkernel/job_decide.rs#L77 "ERRNO_INVAL")) |
| `op` | `1` stop, `2` continue; any other value is `ERRNO_INVAL` ([`src/syscall/microkernel/job_decide.rs:41-43`](../../src/syscall/microkernel/job_decide.rs#L41-L43 "OP_STOP")) |

It answers `0` on success, and also when the target is already in the
state asked for, so a shell racing its own `fg` gets an answer, not an
error ([`src/process/job/stop.rs:65-67`](../../src/process/job/stop.rs#L65-L67 "running"), [`src/syscall/microkernel/job.rs:49`](../../src/syscall/microkernel/job.rs#L49 "continue_group")). A stop whose wait reaches its limit answers `ERRNO_AGAIN`; the job
is flagged, and asking again finishes it ([`src/syscall/microkernel/job.rs:46`](../../src/syscall/microkernel/job.rs#L46 "StopRefused")).

The call reads a few facts about the
caller and the target ([`src/syscall/microkernel/job.rs:32-40`](../../src/syscall/microkernel/job.rs#L32-L40 "Facts")), and `authorize`
decides from them alone, with no kernel state touched ([`src/syscall/microkernel/job_decide.rs:87-107`](../../src/syscall/microkernel/job_decide.rs#L87-L107 "authorize")):

| Case | Answer |
|---|---|
| `pid` wider than 32 bits, or `op` not 1 or 2 | `ERRNO_INVAL` ([`src/syscall/microkernel/job_decide.rs:77-81`](../../src/syscall/microkernel/job_decide.rs#L77-L81 "ERRNO_INVAL")) |
| no caller (kernel context) | `ERRNO_PERM` ([`src/syscall/microkernel/job_decide.rs:88-89`](../../src/syscall/microkernel/job_decide.rs#L88-L89 "caller")) |
| the target is not a child of the caller: it never existed, was reaped, or belongs to another | `ERRNO_PERM` ([`src/syscall/microkernel/job_decide.rs:91-92`](../../src/syscall/microkernel/job_decide.rs#L91-L92 "parent")) |
| the target is in the thread group of the caller itself | `ERRNO_PERM` ([`src/syscall/microkernel/job_decide.rs:94-95`](../../src/syscall/microkernel/job_decide.rs#L94-L95 "caller_tgid")) |
| the target is a foreign guest thread | `ERRNO_PERM` ([`src/syscall/microkernel/job_decide.rs:97-98`](../../src/syscall/microkernel/job_decide.rs#L97-L98 "foreign")) |
| the target is the child of the caller and has ended | `0`, nothing done ([`src/syscall/microkernel/job_decide.rs:100-101`](../../src/syscall/microkernel/job_decide.rs#L100-L101 "ended")) |
| otherwise | stop or continue the thread group of the target ([`src/syscall/microkernel/job_decide.rs:104-105`](../../src/syscall/microkernel/job_decide.rs#L104-L105 "Stop")) |

The argument checks look at nothing but the arguments, so they say nothing
about which pids exist. After them the parent check comes first, and every
pid that is not a child of the caller itself gets the same `ERRNO_PERM` ([`src/syscall/microkernel/job_decide.rs:35-36`](../../src/syscall/microkernel/job_decide.rs#L35-L36 "parent")). The one
other answer an ended target can get is `0`, for a zombie still a
child of the caller, and a parent already knows its own children. This is the
line `MkKill` draws.

## Who may call it

Only the parent of the target. No capability widens that: job control is the
business of a parent, not of a supervisor. A thread of the group of the caller itself
is refused, since the parent of a thread is the thread that created it and a
group that stopped itself would have nothing left to continue it. The thread of
a foreign guest is refused, so the personality stays the only authority over
its guests.

In the capability table the call is gated as `MkKill` and `MkWait` are, by
`caps.can_ipc()` ([`src/syscall/contract/cap_table/mk_ipc.rs:45-51`](../../src/syscall/contract/cap_table/mk_ipc.rs#L45-L51 "MkWait")). A process
that may end its child may also pause it.

## What it does not do

It does not deliver a signal, give a process a way to stop itself, tell
the parent of a stop it did not ask for, or make process groups or a
controlling terminal. The terminal knows which child is in the foreground
because it started it, and it decides where keys go (`MkProcInput`, [`src/syscall/numbers/defs.rs:69`](../../src/syscall/numbers/defs.rs#L69 "MkProcInput")); that
decision stays in userland.

## Proofs

`JobDecideRefinement.lean` holds the extracted `authorize` to the table
above on every input (`authorize_eq`, [`verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean:45`](../../verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean#L45 "authorize_eq")), proves that only the parent of the target
is ever told to act (`authorize_stop_continue`, [`verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean:55`](../../verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean#L55 "authorize_stop_continue")) and that every pid not a
child of the caller gets one answer (`authorize_not_child`, [`verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean:70`](../../verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean#L70 "authorize_not_child")), and pins `decode`
(`decode_spec`, [`verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean:90`](../../verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean#L90 "decode_spec")). The host tests in `userland/kernel_proofs/src/job_control`
run the table case by case ([`userland/kernel_proofs/src/job_control/mod.rs:18-22`](../../userland/kernel_proofs/src/job_control/mod.rs#L18-L22 "job_decide")). The scheduler side is on
[job control](job-control-stop-continue.md#proofs).
