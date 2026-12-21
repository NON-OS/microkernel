# IPC: exit and tests

Part of [IPC](ipc.md).

## When a capsule exits

A send to a capsule that has exited fails at once, even while its process row still exists: `owner_lives` treats a `Zombie` or `Terminated` process as gone ([`src/ipc/nonos_inbox/enqueue.rs:49-57`](../../src/ipc/nonos_inbox/enqueue.rs#L49-L57 "owner_lives")), and `try_enqueue_strict` refuses such an owner ([`src/ipc/nonos_inbox/enqueue.rs:38-40`](../../src/ipc/nonos_inbox/enqueue.rs#L38-L40 "owner_lives")).

At teardown `release_pending_replies_for_pid` drops every pending call the process made or was owed ([`src/process/exit/teardown.rs:70`](../../src/process/exit/teardown.rs#L70 "release_pending_replies_for_pid")). When the process is finalized later, `unregister_for_pid` removes `proc.<pid>`, `stdin.<pid>`, `stdout.<pid>` and `stderr.<pid>` and zeroes every payload still queued in them ([`src/ipc/nonos_inbox/drop_pid.rs:30-34`](../../src/ipc/nonos_inbox/drop_pid.rs#L30-L34 "unregister_for_pid"), [`src/ipc/nonos_inbox/drop_pid.rs:45-49`](../../src/ipc/nonos_inbox/drop_pid.rs#L45-L49 "remove_zeroed")). The output inboxes of a finished child, `stdout.<pid>` and `stderr.<pid>` when it has one, are kept for its parent to drain while `is_retained` says so, and released once both read empty ([`src/syscall/microkernel/proc_output.rs:82-88`](../../src/syscall/microkernel/proc_output.rs#L82-L88 "take_front")); its request and stdin inboxes go ([`src/process/exit/finalize.rs:43-51`](../../src/process/exit/finalize.rs#L43-L51 "is_retained"), [`src/ipc/nonos_inbox/drop_pid.rs:40-43`](../../src/ipc/nonos_inbox/drop_pid.rs#L40-L43 "unregister_all_but_output")). At most `RETAINED_CAP`, 64, such children are kept, and the one with the lowest pid is evicted for a new one ([`src/process/exit/postmortem.rs:29`](../../src/process/exit/postmortem.rs#L29 "RETAINED_CAP"), [`src/process/exit/postmortem.rs:34`](../../src/process/exit/postmortem.rs#L34 "RETAINED_CAP")). [Processes and capsule spawn](processes-and-spawn.md) covers the rest of exit.

## Tests and proofs

The [proof crate](../overview/glossary-peer-list.md#proof-crate) `userland/kernel_proofs` compiles these kernel sources by path and tests them on the host:

- the byte budget ([`userland/kernel_proofs/src/inbox_budget/mod.rs:27`](../../userland/kernel_proofs/src/inbox_budget/mod.rs#L27 "path"));
- the pending call shares ([`userland/kernel_proofs/src/reply_share/mod.rs:25`](../../userland/kernel_proofs/src/reply_share/mod.rs#L25 "path"));
- the held endpoint rule, the addressed send rule, the peer list and the send rule ([`userland/kernel_proofs/src/ipc_held_tests/mod.rs:25-48`](../../userland/kernel_proofs/src/ipc_held_tests/mod.rs#L25-L48 "path"));
- the peer list as the kernel runs it, in `ipc_peers_tests` ([`userland/kernel_proofs/src/ipc_peers_tests.rs:22-26`](../../userland/kernel_proofs/src/ipc_peers_tests.rs#L22-L26 "ipc_held_tests")).

It passed, 3535 tests, on the host on 2026-12-21.

`userland/mechanism_proofs` includes `MAX_MESSAGE_SIZE` from the kernel file ([`userland/mechanism_proofs/src/constants/mod.rs:34`](../../userland/mechanism_proofs/src/constants/mod.rs#L34 "path")); it passed 79 tests, with 1 ignored, on 2026-12-21.
