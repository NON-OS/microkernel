# ADR 0006, extended: the children of a tool end with it, and a start takes no grant

Part of the [proc macro](0006-clang-lld-image-bound-proc-macro.md) page, proposed.
Two kernel changes on the trust path, for cc-test, go-test and rustc-test.

## Why

The children of a process that ends are given to pid 1 and go on
([`finalize.rs:57`](../src/process/exit/finalize.rs#L57 "reparent_orphans"),
[`init.rs:35-40`](../src/process/core/init.rs#L35-L40 "reparent_orphans")).
The end of a tool ends its runs
([`runs.rs:53`](../src/userspace/tool_capsules/runs.rs#L53 "end_tool_runs_of")),
not its children. A build script, a run step or a macro process left by a
tool that failed goes on with its caps, unread. And the tool form ORs the
console grants of an image into the caps of the start
([`tool_again.rs:89`](../src/security/local_build/tool_again.rs#L89 "grants")),
so a tool cannot hold a child below its grants.

## The rule

At the end of the leader of a thread group whose record carries the tool
mark, every child of it outside the group is ended, whatever its own mark,
and none is given to pid 1. A thread of the tool inherits the mark
([`pcb_hold.rs:83`](../src/process/core/pcb_hold.rs#L83 "tool")) and is
the child of its maker, so it runs no rule and is never listed. A child the tool
starts is its own, its parent the group, never a thread
([`attested_parent.rs:69`](../src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs#L69 "own_process")),
and only by the tool form, so it is a local build or one being installed;
the starts that take a thread as parent need ForeignExec
([`mk_device.rs:75`](../src/syscall/contract/cap_table/mk_device.rs#L75 "MkForeignSpawn")),
which a tool does not hold.

- **The mark is read from the record**, `hold.tool`, before the zombie store
  ([`teardown.rs:58`](../src/process/exit/teardown.rs#L58 "Zombie")),
  as the predicate `tool` answers false for a zombie
  ([`tool_mark.rs:53`](../src/process/core/tool_mark.rs#L53 "tool")).
- **When the list is taken.** After the zombie store, before the finalize is queued
  ([`teardown.rs:93`](../src/process/exit/teardown.rs#L93 "enqueue")), under
  the table read lock, in the context that ends the tool. The finalize, run
  by the timer trap of any CPU ([`pending.rs:39`](../src/process/exit/pending.rs#L39 "drain")), gives
  the children to pid 1, so a list taken after the queue could find none.
- **How each is ended.** After the lock is let go, in that same context,
  by a teardown that takes the record listed, not its pid, and ends it only
  while that record is the one in the table and its parent still the tool,
  so a pid used again is never ended. A child the teardown of a dead tool
  ends, and one started with bit 11, is not retained
  ([`teardown.rs:86`](../src/process/exit/teardown.rs#L86 "retain")) among the 64 kept
  ([`postmortem.rs:31`](../src/process/exit/postmortem.rs#L31 "retain")). A
  local build starts nothing, holding no ProcessSpawn
  ([`start_rule.rs:83`](../src/security/local_build/start_rule.rs#L83 "admits")):
  the ending is one level deep.
- **A child still being installed.** It enters the table flagged installing
  ([`create.rs:65`](../src/process/core/table/create.rs#L65 "create_installing")),
  before its mark is set, so the list ends it by its parent alone. Its
  finalize waits for the install to let it go
  ([`finalize.rs:25`](../src/process/exit/finalize.rs#L25 "is_installing")),
  so its pid is not used again while the install publishes under it. The
  install queues it only while its state, read under its state lock, is
  not a zombie; one queued first is taken off by its teardown
  ([`teardown.rs:88`](../src/process/exit/teardown.rs#L88 "remove_from_run_queue")).
  A child put in the table after the list is refused by its install, which
  checks, after the insert and under the state lock of its parent, that
  the parent is neither a zombie nor terminated, and lets that lock go
  before it takes the state lock of the child. Locks are taken in the
  order of the start: the `PENDING` set of a start, the table, the state
  of a record
  ([`child_limits.rs:25`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs#L25 "PENDING")),
  then the run queue.
- **Ends that run no teardown, and the backstop.** A record marked failed
  ([`entered.rs:43`](../src/process/core/entered.rs#L43 "mark_failed")),
  on a failed resume of x86_64 or a failed entry of riscv64 or aarch64, is
  never torn down, and `reparent_orphans` runs in the timer trap. Neither
  tears down there. `mark_failed` itself, once `live_to` lets the state
  lock go, and `reparent_orphans` for a marked leader, flag as ending every
  member of the group of each child outside the dead group, and every
  other member of the group of a tool marked failed, and wake each by
  `wake_process` from a sleep or futex wait, IPC waits among them. `is_dead`
  answers true for a flagged record ahead of its one CPU return
  ([`dead.rs:28`](../src/process/scheduler/selection/dead.rs#L28 "is_dead")),
  so the switch, the tick, the preemptive switch and both yields refuse
  it, and none runs a user instruction again. Its parent is left as it
  is: a flagged record never runs to read it, and is not retained. A job
  queued to the loop of init, a process context, as queued starts are
  ([`loop_impl.rs:63`](../src/userspace/init/supervisor/loop_impl.rs#L63 "service_instance_spawns")),
  and in the predicate that raises its priority, tears down each flagged
  record while that record, not its pid, is the one in the table; the
  members of a tool marked failed are not terminated, so `teardown` runs
  for them.

## A start that takes no grant

The tool form takes a word, bit 11 of the request beside the tool form bit
9 ([`form.rs:30`](../src/syscall/microkernel/proc_spawn/form.rs#L30 "TOOL_FORM")),
that leaves the console grants out of the second step, so the caps of the
child are those asked, held to `LOCAL_CEILING`. It only narrows.
`routes_word` strips it
([`form.rs:67`](../src/syscall/microkernel/proc_spawn/form.rs#L67 "routes_word")),
and any other form that sets it is EINVAL. rustc-test asks it for every
macro process, whose caps are then `0x19`, held by the kernel.

## Proof

| New proof | What it proves |
|---|---|
| a new `tool_children_tests.rs` in `userland/kernel_proofs/src/process/local_build`, the race as a model | for each order of insert, mark, the install check and queue under the state lock, zombie store, list, queue, a drain on another CPU, a pid used again, and a thread of the tool whose maker ends first, each child of the tool outside its group ends or is refused, no thread and no other process is ended, none is given to pid 1, and none is entered after its teardown returns; a flagged child runs no user instruction |
| the same file, the grant word | with the word, the caps are those asked within the ceiling for every grant; without it, as today |
| glue, `start_glue_tests.rs` | `teardown` reads the mark before the zombie store and lists between it and the queue; `reparent_orphans` and `mark_failed` flag every member of the group of a child of a marked leader, and the other members of a tool marked failed, and end none; `is_dead` is true for a flagged record on one CPU and many, for the IPC round trip and the block wait as for the scheduler; the job of init ends a flagged record only by its record; the install checks the state of the parent under its lock after the insert; `MkForeignSpawn` of a tool is EPERM; `routes_word` strips bit 11 |

## Booted tests

| Step | What it proves |
|---|---|
| `run.kill-mid-expansion` of rustc-test | killed during a proc macro expansion, no macro process survives and none is given to pid 1 |
| `run.kill-idle` | killed from another CPU while it runs nowhere, a drain forced at once, its children end |
| `run.kill-mid-start` | killed while a start waits at a pause of a debug feature between the insert and the mark, the child is ended and never runs |
| `run.kill-build-script` | killed with a build script running, the script ends |
| `run.no-grant` | a macro image given a console grant starts with caps `0x19`; bit 11 with any other form is EINVAL |
| the same kills for cc-test | its children end with it too |
| a thread of go-test whose maker ends first | it runs on; the tool and its children are untouched |
| a macro process blocked in a futex with no timeout while a thread of it spins, its tool marked failed on resume | every member is flagged, woken, never run again, and ended by init |

## What it changes for the other tools

cc-test and go-test end their children with them: a child outliving its tool
was a leak. Other processes keep the Linux behaviour.
