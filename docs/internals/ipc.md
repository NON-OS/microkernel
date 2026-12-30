# ipc

`src/ipc/` is the named-inbox message path: a send is routed by service name, checked against the capabilities the endpoint requires, and queued in a kernel inbox under a fixed byte budget; a receive dequeues from it ([`src/ipc/mod.rs:17`](../../src/ipc/mod.rs#L17 "IPC")). The budget bounds what all waiting messages can hold: every inbox together at most 96 MiB and never more than half the kernel heap, one inbox at most 16 MiB, one sender at most half of one inbox in bytes and in messages, and one thread group at most 8 MiB across the inboxes its own threads own.

The object-capability endpoints (`MkEp*`, `MkNtf*`) are a separate path over capability slots; see [capabilities](capabilities.md).

## A message through an inbox

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    caller["capsule send"] -->|syscall| route["kernel_route_ipc_corr"]
    route -->|lookup_service| gate["route_admits"]
    gate -->|caps missing| eacces["EACCES"]
    gate -->|admitted| strict["try_enqueue_strict"]
    strict -->|no inbox or dead owner| esrch["ESRCH"]
    strict -->|owner alive| admit["Held::admit_with"]
    admit -->|over budget or full| eagain["EAGAIN"]
    admit -->|charged| inbox["named inbox"]
    inbox -->|try_dequeue_existing| receiver["capsule receive"]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class caller,receiver ring3
    class route,gate,strict,admit,inbox ring0
    class eacces,esrch,eagain refused
```

## How a send is decided

1. `kernel_route_ipc_corr` looks the target up in the service registry (`ENOENT` if absent), then calls `route_admits` ([`src/ipc/kernel_ipc.rs:31`](../../src/ipc/kernel_ipc.rs#L31 "kernel_route_ipc_corr")).
2. `route_admits` is a capability check: the capability word of the caller must hold what the endpoint requires. A refusal is logged as `[ROUTE-DENY]`, since the gates before it admitted the send ([`src/ipc/route_gate.rs:28`](../../src/ipc/route_gate.rs#L28 "route_admits")). The signed peer list is applied earlier, at name lookup: a process held to a peer list learns only the names on it ([`src/syscall/microkernel/ipc/lookup.rs:58`](../../src/syscall/microkernel/ipc/lookup.rs#L58 "caller_peers")).
3. A capsule service is delivered to `proc.<pid>` of its owner; a kernel-owned endpoint to its own inbox. The message is stamped `proc.<caller>` as sender, and the receiver is woken after a successful enqueue ([`src/ipc/kernel_ipc.rs:43`](../../src/ipc/kernel_ipc.rs#L43 "KERNEL_OWNER")).
4. `try_enqueue_strict` requires the inbox to exist and, unless the kernel owns it, its owner to be alive and not a zombie; it rechecks the owner after taking the registry lock, which closes the race with exit teardown ([`src/ipc/nonos_inbox/enqueue.rs:29`](../../src/ipc/nonos_inbox/enqueue.rs#L29 "try_enqueue_strict")).
5. The inbox admits the message only if its queue has room and the budget admits its cost ([`src/ipc/nonos_inbox/inbox/traffic.rs:28`](../../src/ipc/nonos_inbox/inbox/traffic.rs#L28 "try_enqueue")).

The budget invariant is enforced in `admit_with`, before any count moves ([`src/ipc/nonos_inbox/budget/held.rs:70-81`](../../src/ipc/nonos_inbox/budget/held.rs#L70-L81 "fits")):

```rust
        let fits = |held: usize, max: usize| held.checked_add(cost).is_some_and(|n| n <= max);
        let share = self.share_of(sender);
        if !fits(*total, cap) || !fits(self.bytes, INBOX_BYTES_MAX) {
            return false;
        }
        let own = own && sender != 0;
        if sender != 0 && (!fits(share.bytes, SHARE_BYTES_MAX) || share.slots >= self.slot_share) {
            return false;
        }
        if own && !fits(groups.held_by(sender), OWN_BYTES_MAX) {
            return false;
        }
```

A message costs its payload and both names plus `MESSAGE_OVERHEAD` (128 bytes) ([`src/ipc/nonos_inbox/budget/limits.rs:50`](../../src/ipc/nonos_inbox/budget/limits.rs#L50 "MESSAGE_OVERHEAD")). The live total is also held below what leaves the heap floor free, after a fixed cap alone let IPC drive the heap to its floor (NKA-2026-137, [`src/ipc/nonos_inbox/budget/limits.rs:44`](../../src/ipc/nonos_inbox/budget/limits.rs#L44 "cap_now")).

## Locks

A send takes, in order: the `REGISTRY` read lock ([`src/ipc/nonos_inbox/registry.rs:55`](../../src/ipc/nonos_inbox/registry.rs#L55 "REGISTRY")), the queue lock of the inbox, then the global `TOTAL` books lock ([`src/ipc/nonos_inbox/inbox/books.rs:29`](../../src/ipc/nonos_inbox/inbox/books.rs#L29 "TOTAL")). The owner liveness check reads the process table with the registry unlocked, so no lock is held across both ([`src/ipc/nonos_inbox/enqueue.rs:37`](../../src/ipc/nonos_inbox/enqueue.rs#L37 "unlocked")).

## The message and its MAC

`IpcMessage` carries both names, a timestamp, a correlation word and the payload ([`src/ipc/nonos_channel/message.rs:29`](../../src/ipc/nonos_channel/message.rs#L29 "IpcMessage")). Its checksum is a keyed BLAKE3 under a key derived at boot from the random source; `init_ipc_secret` fails if the RNG cannot answer ([`src/ipc/nonos_channel/hash.rs:27`](../../src/ipc/nonos_channel/hash.rs#L27 "init_ipc_secret")), and that failure stops the boot ([`src/kernel_core/init/entry/init_core_services.rs:48`](../../src/kernel_core/init/entry/init_core_services.rs#L48 "init_ipc_secret")).

## Interfaces

| Item | Where | What it does |
|---|---|---|
| `TOTAL_BYTES_MAX` | [`budget/limits.rs:20`](../../src/ipc/nonos_inbox/budget/limits.rs#L20 "TOTAL_BYTES_MAX") | All inboxes: 96 MiB. |
| `INBOX_BYTES_MAX` | [`budget/limits.rs:21`](../../src/ipc/nonos_inbox/budget/limits.rs#L21 "INBOX_BYTES_MAX") | One inbox: 16 MiB. |
| `SHARE_BYTES_MAX` | [`budget/limits.rs:22`](../../src/ipc/nonos_inbox/budget/limits.rs#L22 "SHARE_BYTES_MAX") | One sender into one inbox: 8 MiB. |
| `OWN_BYTES_MAX` | [`budget/limits.rs:25`](../../src/ipc/nonos_inbox/budget/limits.rs#L25 "OWN_BYTES_MAX") | One thread group, its own inboxes: 8 MiB. |
| `total_cap` | [`budget/limits.rs:30`](../../src/ipc/nonos_inbox/budget/limits.rs#L30 "total_cap") | Half the heap, at most 96 MiB. |
| `register_inbox` | [`register.rs:32`](../../src/ipc/nonos_inbox/register.rs#L32 "register_inbox") | Create a named inbox for an owner pid. |
| `try_dequeue_existing` | [`query.rs:28`](../../src/ipc/nonos_inbox/query.rs#L28 "try_dequeue_existing") | Pop one message. |
| `unregister_for_pid` | [`src/ipc/nonos_inbox/drop_pid.rs:31`](../../src/ipc/nonos_inbox/drop_pid.rs#L31 "unregister_for_pid") | Drop and zero the `proc`, `stdin`, `stdout` and `stderr` inboxes of a dying pid. |
| `StrictEnqueueError` | [`error.rs:45`](../../src/ipc/nonos_inbox/error.rs#L45 "StrictEnqueueError") | `MissingInbox`, `DeadOwner`, `QueueFull` (message returned). |

Paths in the table are under `src/ipc/nonos_inbox/`. Callers: the [syscall](syscall.md) IPC handlers, [kernel_core](kernel-core.md) spawn, which registers the inboxes of a capsule, and process teardown.

## Limits

- No auto-registration: a send to a name with no inbox fails ([`src/ipc/nonos_inbox/registry.rs:17`](../../src/ipc/nonos_inbox/registry.rs#L17 "registry")).
- Kernel-owned reply inboxes (`endpoint.<u64>`) survive the death of a capsule; stale replies are filtered by a generation recheck, not by the inbox ([`src/ipc/nonos_inbox/drop_pid.rs:28`](../../src/ipc/nonos_inbox/drop_pid.rs#L28 "endpoint")).

## Check it yourself

```sh
cargo test --manifest-path userland/kernel_proofs/Cargo.toml own_inboxes
cargo test --manifest-path userland/kernel_proofs/Cargo.toml ipc_peer_list
```

See also: [IPC](../kernel/ipc.md), the [IPC ABI](../abi/ipc.md), [IPC services](../userland/ipc-services.md), [services](services.md).
