# Processes and capsule spawn: exit and reaping

Part of [Processes and capsule spawn](processes-and-spawn.md).

## Exit and reaping

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
stateDiagram-v2
    [*] --> Ready
    Ready --> Running
    Running --> Ready
    Running --> Sleeping
    Sleeping --> Ready
    Running --> Zombie
    Sleeping --> Zombie
    Ready --> Zombie
    Zombie --> Terminated
    Terminated --> [*]
```

A process ends in one of three ways, all through `exit_and_yield` or `teardown`: it calls `MkExit` or `MkExitGroup` (`src/syscall/microkernel/process.rs`, `fn sys_exit`), a fault in ring 3 or a signal kills it (`src/process/exit/exit_and_yield.rs`, `fn exit_and_yield`), or another process ends it with `MkKill`.

`MkExit` ends the calling thread alone; the process ends when its first thread, the leader, ends. `MkExitGroup` ends the whole process from any of its threads: every other live member of the thread group, the leader among them, is torn down with the given code, and then the caller, so the `MkWait` of the parent reads that code (`end_group_on_exit`, [`src/process/exit/group_exit.rs:45-47`](../../src/process/exit/group_exit.rs#L45-L47 "end_group_on_exit")). The teardown is the one a fault in ring 3 uses (`end_group`, [`src/process/exit/fault_group.rs:55-91`](../../src/process/exit/fault_group.rs#L55-L91 "end_group")), so a leader blocked in a long call ends as a thread on a fault does. A thread of a foreign guest ends alone, since its supervisor owns the process of the guest.

`teardown` runs at once (`src/process/exit/teardown.rs`, `fn teardown`, which calls `fn end_record`):

- When the thread whose exit frees the tables of the process ends, it releases the surfaces the thread group holds (surfaces, like device claims, belong to the group, so the exit of a worker thread leaves them); then every MMIO, IRQ, DMA and PIO grant it holds in the [hardware broker](hardware-broker.md), in `release_all_for_pid` and its neighbours (`src/process/exit/teardown.rs`, `fn teardown`). The MMIO release also drops the device claims of the process, which stops each device mastering the bus before its DMA buffers are freed; [Hardware broker](hardware-broker.md#revocation) gives the order.
- It drops the calls the process made and the replies it owed, with `release_pending_replies_for_pid` (`src/process/exit/teardown.rs`, `fn teardown`).
- It marks the process `Zombie` and releases its names, its endpoints and its reply inbox, with `release_names` (`src/process/exit/teardown.rs`, `fn teardown`), so a relaunch does not collide with the names of the dead process.
- It records the exit code for the parent with `reap_log::record` and queues the process for finalization (`src/process/exit/teardown.rs`, `fn end_record`).
- When the process is the leader of a tool (cc-test, go-test, rustc-test), it first ends each child of the tool outside its thread group with code 137, by the record it listed and only while the tool is still its parent, and keeps no output of it; no child of a tool is given to pid 1 (`src/process/exit/tool_children.rs`, `fn list` and `fn end`).

`finalize_teardown` runs later, from a timer tick, once `drain` finds no CPU still using the page tables of the process (`src/process/exit/pending.rs`, `fn drain`). It frees the address space, drops the [inboxes](../overview/glossary-hardware-broker.md#inbox) or keeps the output inbox for the parent, reparents orphans with `reparent_orphans` and removes the process row (`src/process/exit/finalize.rs`, `fn finalize_teardown`). Removing the row sets the state to `Terminated` first, in `terminate_process` (`src/process/core/table/ops.rs`, `fn terminate_process`).

A thread whose saved context the resume refuses, such as a stack pointer of 0, or whose first entry fails, ends with its whole group. `mark_failed` sets the ending flag on the leader, then on each member, and raises init (`src/process/core/ending.rs`, `fn flag_group`). A flagged record counts as dead on every CPU count, so it is never resumed (`src/process/scheduler/selection/dead.rs`, `fn is_dead`). A thread made in a flagged group is refused, read after its insert (`src/process/core/table/thread_end.rs`, `fn parent_ended`), and a flagged thread parks on entry to each syscall and before any return to user from a syscall or a trap, on every arch (`src/process/exit/park.rs`, `fn park_if_ending`). On x86_64 the trap shims call it off an IST stack (`src/interrupts/isr/trampolines/shims/user_return.rs`, `fn leave`); a trap on an IST stack, a broker device line and an IPI leave the thread to the next tick, which parks it. Init then tears each one down with status -1, the members first and the leader last (`src/process/exit/ended_flagged.rs`, `fn end_flagged`). A child of a tool that the end of the tool did not reach, one its list missed or one dead already whose threads run on, has its group flagged the same way and takes parent 0, so it is given to no one and no process that takes the pid of the tool again is its parent (`src/process/core/init.rs`, `fn reparent_orphans`; `src/process/core/ending.rs`, `fn flag_orphan`). A record with parent 0 is not kept for a wait. Init and its threads are left `Terminated(-1)` as before, and so is an aarch64 or riscv64 entry that fails once the CPU has loaded the tables of the process, since a teardown would free them under it (`src/process/core/entered.rs`, `fn mark_failed_on_tables`).

`MkWait(pid, timeout_ms)` is for the parent only. `sys_wait` returns the exit code of the child, `ECHILD` for a pid that is not a child of the caller, or `ETIMEDOUT` when the deadline passes; it checks every `SLICE_MS`, 5 ms, and a `timeout_ms` of 0 checks once and returns (`src/syscall/microkernel/wait.rs`, `fn sys_wait`). After the row is gone the code is read from the reap log, which keeps 64 entries and drops the lowest pid first, as `record` does (`src/process/exit/reap_log.rs`, `fn record`).

`MkKill(pid, sig)` accepts only `SIGINT`, `SIGTERM` and `SIGKILL`. `sys_kill` lets a parent end its child, a supervisor end its guest, and a holder of `ProcessControl` or `Admin` end anything, and gives the exit code 128 plus the signal (`src/syscall/microkernel/kill.rs`, `fn sys_kill`). The signal numbers are 2, 15 and 9: `SIGINT` (`src/process/signal/constants.rs`, `const SIGINT`), `SIGTERM` (`src/process/signal/constants.rs`, `const SIGTERM`) and `SIGKILL` (`src/process/signal/constants.rs`, `const SIGKILL`).

`MkJob(pid, op)` stops (`op` 1) or continues (`op` 2) a native child of the parent itself, for the job control of a shell (`src/syscall/microkernel/job.rs`, `fn sys_job`; what it may do is `src/syscall/microkernel/job_decide.rs`). A stopped thread keeps its state; a flag beside it makes `claim` and `run_on` refuse it (`src/process/job/`). How a stop works and what proves it is [job control](job-control-stop.md).

A capsule whose name starts with `driver.` and that exits on its own with a status other than 0 gets a serial line from the kernel, as `told` decides: status 2 is read as no device present, 3 as a controller present with nothing behind it to serve, and 6 as a device that never came up, in `words` (`src/process/exit/end_rule.rs`, `fn words`).
