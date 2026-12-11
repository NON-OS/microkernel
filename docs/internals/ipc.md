# ipc

`src/ipc/` is the kernel message passing: byte-budgeted per-name inbox queues, MAC-authenticated messages, and the router helpers the IPC syscalls call. Capsules never share memory to talk; they send messages that wait in kernel inboxes, under a fixed byte budget that bounds how much memory all the waiting messages can hold.

The budget is the load-bearing invariant: all inboxes together hold at most 96 MiB and never more than half the kernel heap, a thread group at most 8 MiB across the inboxes its own threads own, one inbox at most 16 MiB, and one sender, a whole thread group, at most half of any the bytes of one inbox and half of its messages.

## A message through an inbox

```mermaid
flowchart TB
    send["syscall ipc send"] --> route["kernel_route_ipc_corr<br/>kernel_ipc.rs:27"]
    route --> perm["route_admits<br/>route_gate.rs:28"]
    perm --> enq["try_enqueue_strict<br/>nonos_inbox/enqueue.rs:29"]
    enq --> budget["Held::admit_with vs budget<br/>nonos_inbox/budget/held.rs:61"]
    budget -->|over budget| reject["StrictEnqueueError"]
    budget -->|ok| inbox[("named inbox")]
    recv["syscall ipc recv"] --> deq["try_dequeue_existing<br/>nonos_inbox/query.rs:28"]
    inbox --> deq
    channel["IpcMessage"] -.MAC.- hash["channel MAC (crypto)"]
```

A send resolves a permission (the caller must be on the peer list of the target), then enqueues into the named inbox, where the byte budget decides whether the message is admitted or rejected. A receive dequeues from the inbox. An `IpcMessage` carries a MAC computed with the per-boot IPC secret.

## The subtree

```
src/ipc/
  mod.rs
  kernel_ipc.rs      router helpers for the IPC syscalls (permission + route)
  nonos_inbox/       the budgeted per-name inbox queues
    budget.rs        TOTAL_BYTES_MAX / INBOX_BYTES_MAX / SHARE_BYTES_MAX / OWN_BYTES_MAX and admission
    registry.rs      register_inbox, try_enqueue_strict, try_dequeue_existing
    take.rs, waiter.rs, drop_pid.rs, stats.rs
  nonos_channel/     MAC-authenticated messages
    message.rs (IpcMessage), hash.rs
```

## Key items

| Item | Where | What it does |
|---|---|---|
| `TOTAL_BYTES_MAX` | [`src/ipc/nonos_inbox/budget/limits.rs:20`](../../src/ipc/nonos_inbox/budget/limits.rs#L20 "TOTAL_BYTES_MAX") | All inboxes together: 96 MiB. |
| `INBOX_BYTES_MAX` | [`src/ipc/nonos_inbox/budget/limits.rs:21`](../../src/ipc/nonos_inbox/budget/limits.rs#L21 "INBOX_BYTES_MAX") | One inbox: 16 MiB. |
| `SHARE_BYTES_MAX` | [`src/ipc/nonos_inbox/budget/limits.rs:22`](../../src/ipc/nonos_inbox/budget/limits.rs#L22 "SHARE_BYTES_MAX") | One sender into one inbox: 8 MiB (half an inbox). |
| `OWN_BYTES_MAX` | [`src/ipc/nonos_inbox/budget/limits.rs:25`](../../src/ipc/nonos_inbox/budget/limits.rs#L25 "OWN_BYTES_MAX") | One thread group across the inboxes its own threads own: 8 MiB. |
| `total_cap` | [`src/ipc/nonos_inbox/budget/limits.rs:30`](../../src/ipc/nonos_inbox/budget/limits.rs#L30 "total_cap") | The total on this machine: half the kernel heap, at most `TOTAL_BYTES_MAX`. |
| `try_enqueue_strict` | [`src/ipc/nonos_inbox/enqueue.rs:29`](../../src/ipc/nonos_inbox/enqueue.rs#L29 "try_enqueue_strict") | Budgeted enqueue; fails if over budget. |
| `try_dequeue_existing` | [`src/ipc/nonos_inbox/query.rs:28`](../../src/ipc/nonos_inbox/query.rs#L28 "try_dequeue_existing") | Pop one message from an inbox. |
| `register_inbox` | [`src/ipc/nonos_inbox/register.rs:32`](../../src/ipc/nonos_inbox/register.rs#L32 "register_inbox") | Create a named inbox for an owner pid. |
| `struct IpcMessage` | [`src/ipc/nonos_channel/message.rs:29`](../../src/ipc/nonos_channel/message.rs#L29 "IpcMessage") | The wire envelope (`validate_integrity` at `:71`). |
| `route_admits` | [`src/ipc/route_gate.rs:28`](../../src/ipc/route_gate.rs#L28 "route_admits") | Peer-list permission check before a send. |
| `kernel_route_ipc_corr` | [`src/ipc/kernel_ipc.rs:31`](../../src/ipc/kernel_ipc.rs#L31 "kernel_route_ipc_corr") | Route a message to an inbox. |

## Wiring

- **Called by:** the [syscall](syscall.md) IPC handlers (`send`, `recv_from`, `reply`, `proc_stdin`, private write), [kernel_core](kernel-core.md) spawn (which registers a capsule inboxes at install), and [userspace](userspace.md) init (the boot frame).
- **Calls into:** [process](process.md) for pids and peer lists, and [crypto](crypto.md) for the channel MAC (`hash.rs`). Callers copy user buffers through [usercopy](syscall.md#usercopy) before enqueuing.

## See also

- [IPC](../kernel/ipc.md) and the [IPC ABI](../abi/ipc.md): the behavior and the message formats.
- [IPC services](../userland/ipc-services.md): the services capsules reach over IPC by name.
- [services](services.md): the registry that names the endpoints.
- [syscall](syscall.md): the handlers that call the router here.
