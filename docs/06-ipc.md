# 6. IPC

Capsules talk through inboxes the kernel keeps. A message is copied into the
kernel when it is sent, so a message gives the sender and the receiver no
shared memory, and a send to a named endpoint reaches it only after the
kernel has checked the sender against what the endpoint requires. A message
carries at most 1 MiB. Capsules that hold the right capabilities can still
share pages outside IPC: surfaces (`MkSurfaceShare`, `MkSurfaceAttach`),
guest pages (`MkPeerMap`, `MkPeerPin`) and DMA windows (`MkDmaMap`).

## 6.1 A send by name

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    s["MkIpcSend<br/>endpoint, buffer, length"]:::ring3
    d["dispatch<br/>caller holds IPC"]:::ring0
    l["length check, copy in<br/>1 byte to 1 MiB"]:::ring0
    r["redirect_reply<br/>a reply?"]:::ring0
    g["as_addressed<br/>endpoint caps, reach gate, owner gates"]:::ring0
    k["kernel_route_ipc_corr<br/>route_admits, then enqueue"]:::ring0
    q["receiver, ring 3<br/>woken, reads its inbox"]:::ring3
    rk["own reply inbox<br/>for a kernel round trip"]:::ring0
    e1["EINVAL: length<br/>EFAULT: bad buffer, ENOMEM"]:::refused
    e2["EPERM"]:::refused
    e3["EACCES"]:::refused
    e4["EAGAIN: inbox or share full<br/>ESRCH: receiver gone<br/>ENOENT: endpoint gone"]:::refused
    s --> d
    d -->|"no IPC"| e2
    d --> l
    l -->|"refused"| e1
    l -->|"copied in"| r
    r -->|"a caller waits"| q
    r -->|"caller gone or unreachable"| e2
    r -->|"caller inbox full or gone"| e1
    r -->|"no call waiting"| rk
    r -->|"addressed"| g
    g -->|"a gate fails"| e2
    g -->|"all pass"| k
    k -->|"caps fall short"| e3
    k -->|"queued"| q
    k -->|"not queued"| e4
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

- Before the handler runs, dispatch refuses a caller without `IPC`
  ([`mk_ipc.rs:22`](../src/syscall/contract/cap_table/mk_ipc.rs#L22 "check")).
- The length is checked before any copy, so a capsule cannot force a large
  allocation ([`send.rs:42`](../src/syscall/microkernel/ipc/send.rs#L42 "send_with_correlation"), [`limits.rs:26`](../src/ipc/nonos_channel/limits.rs#L26 "MAX_MESSAGE_SIZE")).
- A send to the reply endpoint of the sender is a reply. If a caller waits in
  `MkIpcCall`, the reply goes to it once the kernel has checked that the
  inbox is still its own and the caller is still reachable, and answers
  EFAULT when the inbox of the caller cannot take the reply. Otherwise it
  stays in the reply inbox of the sender for a kernel round trip. Neither
  goes through the router ([`send_redirect.rs:36`](../src/syscall/microkernel/ipc/send_redirect.rs#L36 "redirect_reply")).
- Any other send passes three gates, each answering EPERM ([`send_address.rs:46`](../src/syscall/microkernel/ipc/send_address.rs#L46 "as_addressed")):
  the caller holds every bit the endpoint requires ([`send_caps.rs:40`](../src/syscall/microkernel/ipc/send_caps.rs#L40 "caller_satisfies_endpoint"));
  the reach gate ([`peers_check.rs:58`](../src/services/registry/peers_check.rs#L58 "caller_may_reach")),
  where a program this machine built reaches only `vfs_pool`, a capsule only
  the services on the signed peer list of its manifest, a workbench member
  only what its workbench allows, a capsule on the kernel peer list only its
  peers, and a held endpoint takes only the services named for it; and, unless the endpoint belongs to the kernel or
  the caller, the capability and held gates of every endpoint the owner
  serves, since all of them land in one inbox ([`send_address.rs:28`](../src/syscall/microkernel/ipc/send_address.rs#L28 "caller_may_address")).
- The router looks the endpoint up again, checks the bits the kernel keeps
  for the caller and answers EACCES when they fall short ([`route_gate.rs:28`](../src/ipc/route_gate.rs#L28 "route_admits")),
  then queues the message ([`kernel_ipc.rs:31`](../src/ipc/kernel_ipc.rs#L31 "kernel_route_ipc_corr")).
- `MkIpcCall` sends through the same path and can also answer EBUSY or ESRCH
  when the server cannot take another pending call ([`sys_ipc_call.rs:33`](../src/syscall/microkernel/ipc/call/sys_ipc_call.rs#L33 "sys_ipc_call")).
  `MkIpcSendToPid` writes to `proc.<pid>`; it checks the reach gate and the
  gates of every endpoint that pid serves, and answers ENOENT for a receiver
  that is gone and EBUSY for a full inbox ([`src/syscall/microkernel/ipc/send_to_pid.rs:36`](../src/syscall/microkernel/ipc/send_to_pid.rs#L36 "sys_ipc_send_to_pid")).

## 6.2 What an endpoint requires

Every capsule service endpoint requires `IPC`. The 11 network service names,
from `net.core` to `net.socks5`, also require `Network`, `keyring` requires
`Keyring` and `crypto_pool` requires `Crypto` ([`policy.rs:26`](../src/services/registry/policy.rs#L26 "NETWORK_SERVICES")).
A `ForeignExec` holder without `Network` reaches the anonymity fronts
`net.anon` and `net.socks5`, and no other network service ([`policy.rs:72`](../src/services/registry/policy.rs#L72 "admits_foreign")).

Most driver endpoints are held. The wired network drivers take messages only
from `net.core` and `net.l2` ([`held_cards.rs:46`](../src/services/registry/held_cards.rs#L46 "WIRED_STACK")),
the display drivers only from the compositor ([`src/services/registry/held_table.rs:79`](../src/services/registry/held_table.rs#L79 "DISPLAY_CALLERS")),
and the keyboard and pointer drivers, USB storage, the random source, smart
card and security key from no capsule ([`src/services/registry/held_table.rs:32`](../src/services/registry/held_table.rs#L32 "HELD")).
Storage controller drivers such as `driver.nvme0` are on no held list.
The kernel peer list holds `shield_prover` to `shield.core` alone ([`peers.rs:27`](../src/services/registry/peers.rs#L27 "PEERS")),
and a capsule whose manifest carries a signed peer list is held to it
([`src/services/registry/peers_signed.rs:67`](../src/services/registry/peers_signed.rs#L67 "admits_send")).

A process receives only from its own `proc.<pid>` or an endpoint it owns,
and every owned service endpoint is read from `proc.<pid>`. An unknown
endpoint gets ENOENT; one owned by another process gets EACCES ([`inbox_name.rs:32`](../src/syscall/microkernel/ipc/inbox_name.rs#L32 "resolve_for_recv")).

## 6.3 Budgets

All inboxes together hold at most 96 MiB, or half the kernel heap if that is
less, and never so much that the heap falls below its floor. One inbox holds
at most 16 MiB. One sender, a thread group, holds at most half of the bytes
and half of the slots of any one inbox. Each message counts its two names
and 128 bytes of overhead ([`limits.rs:20`](../src/ipc/nonos_inbox/budget/limits.rs#L20 "TOTAL_BYTES_MAX")).
A sender that fills its share gets EAGAIN from `MkIpcSend` and EBUSY from
`MkIpcSendToPid`, which leaves the other half of that inbox to the rest.

## 6.4 Limits

- Beyond the kernel peer list, a capsule is held by its capabilities, the
  held endpoints, the signed peer list of its manifest (required in
  production) and, inside a workbench, the workbench rule.
- A reply left in the reply inbox of the sender returns 0 even when the
  inbox cannot take it.
- The budget bounds one sender per inbox, not senders acting together, and
  not one sender across many inboxes.
- More: [IPC](kernel/ipc.md), [who may send](kernel/ipc-who-may-send.md).

## 6.5 Check it yourself

```
grep -n "MAX_MESSAGE_SIZE" src/ipc/nonos_channel/limits.rs     # 1 MiB
grep -n "_BYTES_MAX" src/ipc/nonos_inbox/budget/limits.rs      # 96 MiB, 16 MiB, half
```
