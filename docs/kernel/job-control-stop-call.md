# Job control: the call

`MkJob` as a caller sees it: its arguments, its answers and who may make
it. How a stop works is on [job control](job-control-stop.md).

## The call

One number, `MkJob` (tag `MJOB`, `src/syscall/numbers/defs.rs`), with two
arguments:

| Argument | Meaning |
|---|---|
| `pid` | the child to act on; wider than 32 bits is `ERRNO_INVAL` |
| `op` | `1` stop, `2` continue; any other value is `ERRNO_INVAL` |

It answers `0` on success, and also when the target is already in the
state asked for, so a shell racing its own `fg` gets an answer, not an
error. A stop whose wait reaches its limit answers `ERRNO_AGAIN`; the job
is flagged, and asking again finishes it.

The call (`src/syscall/microkernel/job.rs`) reads a few facts about the
caller and the target, and `authorize` in `src/syscall/microkernel/job_decide.rs`
decides from them alone, with no kernel state touched:

| Case | Answer |
|---|---|
| `pid` wider than 32 bits, or `op` not 1 or 2 | `ERRNO_INVAL` |
| no caller (kernel context) | `ERRNO_PERM` |
| the target is not a child of the caller: it never existed, was reaped, or belongs to another | `ERRNO_PERM` |
| the target is in the thread group of the caller itself | `ERRNO_PERM` |
| the target is a foreign guest thread | `ERRNO_PERM` |
| the target is the child of the caller and has ended | `0`, nothing done |
| otherwise | stop or continue the thread group of the target |

The argument checks look at nothing but the arguments, so they say nothing
about which pids exist. After them the parent check comes first, and every
pid that is not a child of the caller itself gets the same `ERRNO_PERM`. The one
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
`caps.can_ipc()` (`src/syscall/contract/cap_table/mk_ipc.rs`). A process
that may end its child may also pause it.

## What it does not do

It does not deliver a signal, give a process a way to stop itself, tell
the parent of a stop it did not ask for, or make process groups or a
controlling terminal. The terminal knows which child is in the foreground
because it started it, and it decides where keys go (`MkProcInput`); that
decision stays in userland.

## Proofs

`JobDecideRefinement.lean` holds the extracted `authorize` to the table
above on every input (`authorize_eq`), proves that only the parent of the target
is ever told to act (`authorize_stop_continue`) and that every pid not a
child of the caller gets one answer (`authorize_not_child`), and pins `decode`
(`decode_spec`). The host tests in `userland/kernel_proofs/src/job_control`
run the table case by case. The scheduler side is on
[job control](job-control-stop-continue.md#proofs).
