# ADR 0006, extended: the children of a tool end with it, and a start takes no grant

Part of the [proc macro](0006-clang-lld-image-bound-proc-macro.md) page, accepted.
Two kernel changes on the trust path, for cc-test, go-test and rustc-test.

## Why

The children of a process that ends are given to pid 1 and go on
([`finalize.rs:59`](../src/process/exit/finalize.rs#L59 "reparent_orphans"),
[`init.rs:39-48`](../src/process/core/init.rs#L39-L48 "reparent_orphans")).
The end of a tool ends its runs
([`runs.rs:53`](../src/userspace/tool_capsules/runs.rs#L53 "end_tool_runs_of")),
not its children. A build script, a run step or a macro process left by a
tool that failed goes on with its caps, unread. And the tool form ORs the
console grants of an image into the caps of the start
([`src/security/local_build/tool_again.rs:98`](../src/security/local_build/tool_again.rs#L98 "grants")),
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
  ([`teardown.rs:66`](../src/process/exit/teardown.rs#L66 "Zombie")),
  as the predicate `tool` answers false for a zombie
  ([`tool_mark.rs:53`](../src/process/core/tool_mark.rs#L53 "tool")).
- **When the list is taken.** After the zombie store, before the finalize is queued
  ([`teardown.rs:103`](../src/process/exit/teardown.rs#L103 "enqueue")), under
  the table read lock, in the context that ends the tool. The finalize, run
  by the timer trap of any CPU ([`pending.rs:39`](../src/process/exit/pending.rs#L39 "drain")), gives
  the children to pid 1, so a list taken after the queue could find none.
- **How each is ended.** After the lock is let go, in that same context,
  by a teardown that takes the record listed, not its pid, and ends it only
  while that record is the one in the table and its parent still the tool,
  so a pid used again is never ended. A child the teardown of a dead tool
  ends, and one started with bit 11, is not retained
  ([`teardown.rs:94`](../src/process/exit/teardown.rs#L94 "retain")) among the 64 kept
  ([`postmortem.rs:31`](../src/process/exit/postmortem.rs#L31 "retain")). A
  local build starts nothing, holding no ProcessSpawn
  ([`start_rule.rs:83`](../src/security/local_build/start_rule.rs#L83 "admits")):
  the ending is one level deep.
- **A child still being installed.** It enters the table flagged installing
  ([`create_copy.rs:29`](../src/process/core/table/create_copy.rs#L29 "create_installing")),
  before its mark is set, so the list ends it by its parent alone. Its
  finalize waits for the install to let it go
  ([`finalize.rs:25`](../src/process/exit/finalize.rs#L25 "is_installing")),
  so its pid is not used again while the install publishes under it. The
  install queues it only while its state, read under its state lock, is
  not a zombie; one queued first is taken off by its teardown
  ([`teardown.rs:96`](../src/process/exit/teardown.rs#L96 "remove_from_run_queue")).
  A child put in the table after the list is refused by its install, which
  checks, after the insert and under the state lock of its parent, that
  the parent is neither a zombie nor terminated, and lets that lock go
  before it takes the state lock of the child. Locks are taken in the
  order of the start: the `PENDING` set of a start, the table, the state
  of a record
  ([`child_limits.rs:25`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs#L25 "PENDING")),
  then the run queue.
- **A record that fails, and the backstop.** `mark_failed`
  ([`entered.rs:44`](../src/process/core/entered.rs#L44 "mark_failed")),
  on a context the resume of x86_64 refuses, such as a stack pointer of 0
  ([`validate_resume.rs:30`](../src/arch/x86_64/context/switch/validate_resume.rs#L30 "rsp == 0")),
  or a failed entry of riscv64 or aarch64, stores a terminated state no
  teardown follows ([`teardown.rs:36`](../src/process/exit/teardown.rs#L36 "Terminated")),
  so its other threads run on. It sets the ending flag of its group
  instead, its state left live; pid 1 and kernel threads keep the
  behaviour of today. `reparent_orphans`, in the timer trap, and the rule
  for a listed child already terminated, flag the group of each child of
  a marked leader. The flag goes on the leader first, then on each member,
  each woken by `wake_process`; `spawn_thread_parked` reads the flag of
  the leader after the insert, beside `parent_ended`
  ([`thread_spawn.rs:92`](../src/process/core/table/thread_spawn.rs#L92 "parent_ended")).
  A record flagged for a dead parent takes parent 0, so no process that
  takes the pid of the tool again is its parent
  ([`src/syscall/microkernel/kill.rs:44`](../src/syscall/microkernel/kill.rs#L44 "is_parent")).
  `is_dead` answers true for a flagged record on every CPU count
  ([`dead.rs:30`](../src/process/scheduler/selection/dead.rs#L30 "is_dead")),
  so no resume runs it, and the return to user of a syscall or trap parks
  a flagged thread. Init, in its loop
  ([`loop_impl.rs:64`](../src/userspace/init/supervisor/loop_impl.rs#L64 "service_instance_spawns")),
  scans the table and tears down each flagged record still in it, the
  leader last, which runs the rule for a tool. No queue: a flagging site
  sets flags and an atomic count and calls `priority::raise`, made visible
  to the process module,
  ([`priority.rs:47`](../src/userspace/init/instance_spawn/priority.rs#L47 "raise")),
  so a Normal spinner on each CPU does not starve init, which lowers
  itself only when the count and its other work are 0.

## A start that takes no grant

The tool form takes a word, bit 11 of the request beside the tool form bit
9 ([`form.rs:30`](../src/syscall/microkernel/proc_spawn/form.rs#L30 "TOOL_FORM")),
that leaves the console grants out of the second step, so the caps of the
child are those asked, held to `LOCAL_CEILING` without FileSystem. It only narrows.
`routes_word` strips it on the tool form alone
([`form.rs:73`](../src/syscall/microkernel/proc_spawn/form.rs#L73 "routes_word")),
which keeps it for every other form, so there it is EINVAL. rustc-test asks it for every
macro process: asked `0x59`, it gets `0x19`.

## Proof

| New proof | What it proves |
|---|---|
| a new `tool_children_tests.rs` in `userland/kernel_proofs/src/process/local_build`, the race as a model | for each order of insert, mark, the install check and queue under the state lock, zombie store, list, queue, a drain on another CPU, a pid used again, a thread of the tool whose maker ends first, a thread made while its group is flagged, and a failed resume, each child of the tool outside its group ends or is refused, no thread and no other process is ended, none is given to pid 1, and none is entered after its teardown returns; a flagged child runs no user instruction |
| the same file, the grant word | with the word, the caps are those asked within the ceiling less FileSystem for every grant; without it, as today |
| glue, `start_glue_tests.rs` | `teardown` reads the mark before the zombie store and lists between it and the queue; `mark_failed` flags its group and stores no dead state; `reparent_orphans` and the rule flag the group of a child of a marked leader and of a listed child already terminated, and end none; a thread made after the flag is refused; a record flagged for a dead parent has parent 0, one flagged by `mark_failed` keeps its own; pid 1 and kernel threads are never flagged; `is_dead` is true for a flagged record on one CPU and many, for the IPC round trip and the block wait as for the scheduler; init alone tears a flagged record down, and only by its record; the install checks the state of the parent under its lock after the insert; `MkForeignSpawn` of a tool is EPERM; the tool form strips bit 11 and every other form with it is EINVAL; a flagged thread returns to no user instruction from a syscall or a trap; the flagging raises init |

The booted steps are on the [tests](0006-clang-lld-image-bound-proc-macro-tests.md) page.

## What it changes for the other tools

cc-test and go-test end their children with them: a child outliving its tool
was a leak. Other processes keep the Linux behaviour, except that any process
whose resume or entry fails now has its whole group ended, not left running.
