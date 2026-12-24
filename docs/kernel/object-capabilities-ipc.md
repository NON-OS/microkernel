# Object capabilities: endpoints and notifications

An endpoint carries short messages between threads that hold a capability to
it; a notification carries bits. Both are objects in the
[capability table](object-capabilities-table.md), so who may talk to whom is
exactly who holds which capability.

## Messages

A message is at most 64 bytes, carried as eight little-endian words
([`src/syscall/microkernel/capability/message.rs:16-18`](../../src/syscall/microkernel/capability/message.rs#L16-L18 "64 bytes")).
A send blocks until a receiver takes it. Each thread has its own IPC state,
so threads of one process can block, send and receive at once
([`src/capabilities/core/rendezvous.rs:16-23`](../../src/capabilities/core/rendezvous.rs#L16-L23 "own IPC state")).
Sending needs the Send right of the endpoint capability and receiving needs
Receive ([`src/capabilities/core/ipc/rule.rs:33`](../../src/capabilities/core/ipc/rule.rs#L33 "RIGHT_SEND"),
[`src/capabilities/core/ipc/rule.rs:61`](../../src/capabilities/core/ipc/rule.rs#L61 "RIGHT_RECV")).

The receiver never trusts the sender to say who it is. It learns the badge
of the capability the message came through, which the holder of the root
set with `KMNT` before handing the copy out; every IPC step takes the badge
from the capability, never from the sender
([`src/syscall/microkernel/capability/objects.rs:91-95`](../../src/syscall/microkernel/capability/objects.rs#L91-L95 "badge")).
A server can give each client its own badged copy and tell clients apart by
badge.

## Calls and replies

| Call | Arguments | Behaviour |
|---|---|---|
| `KSND` | `ep, msg, len, cap` | blocks until a receiver takes the message |
| `KCAL` | `ep, msg, len, reply, rlen, cap` | sends, then waits for the one reply; returns its length |
| `KRCV` | `ep, buf, len, info, timeout_ns` | returns the message length, the badge and any capability in `info` |
| `KRPY` | `ep, msg, len, buf, blen, info` | answers the call taken, then receives the next unless `ep` is 0 |

From [`src/syscall/microkernel/capability/endpoint.rs:50-104`](../../src/syscall/microkernel/capability/endpoint.rs#L50-L104 "sys_ep_reply_receive").
The receive `info` is 16 bytes: the caller puts the slot a capability may
land in at offset 8, and the kernel writes the badge at 0 and the slot where
a capability landed at 8, 0 for none
([`src/syscall/microkernel/capability/endpoint.rs:16-24`](../../src/syscall/microkernel/capability/endpoint.rs#L16-L24 "info")).

A reply is one-shot: the server answers the call it took, the caller runs
again with the reply, and the right to reply is spent. A reply carries
badge 0 ([`src/capabilities/core/ipc/reply.rs:23-26`](../../src/capabilities/core/ipc/reply.rs#L23-L26 "reply")).

## Carrying a capability

A send may carry one capability. That is the only way a capability reaches
another process. It needs Send and Grant on the endpoint, and a receiver
already waiting that named an empty slot its table admits; otherwise the
send is refused and nothing changes. The copy in the receiver table is
derived from the slot of the sender, so a revoke by the sender reaches it
([`src/capabilities/core/ipc/transfer.rs:27-34`](../../src/capabilities/core/ipc/transfer.rs#L27-L34 "transfer")).
A send with a capability and no receiver waiting fails with `EAGAIN`
([`src/syscall/microkernel/capability/endpoint.rs:56-58`](../../src/syscall/microkernel/capability/endpoint.rs#L56-L58 "EAGAIN")).

## Notifications

`KSIG` ORs bits into the word of a notification; `KWAI` takes the pending
bits, clears them and writes them as eight bytes, waiting up to its timeout
([`src/syscall/microkernel/capability/endpoint.rs:106-125`](../../src/syscall/microkernel/capability/endpoint.rs#L106-L125 "sys_ntf_wait")).
Neither call blocks inside the core; a waiting thread sleeps in the
scheduler until a signal comes
([`src/capabilities/core/ipc/notify.rs:17-20`](../../src/capabilities/core/ipc/notify.rs#L17-L20 "signal")).
A signal never blocks the signaller, so a notification suits an interrupt
handler or a producer that must not wait on its consumer.

## Waiting, waking, and endings

A timeout of 0 does not wait, `u64::MAX` waits until the call ends, and any
other value is rounded up to whole milliseconds
([`src/syscall/microkernel/capability/message.rs:95-102`](../../src/syscall/microkernel/capability/message.rs#L95-L102 "deadline")).
No wake is lost: the sleeper reads its wake count in the same locked step
that finds its call pending, and a delivery changes the state before it
wakes ([`src/capabilities/calls.rs:21-24`](../../src/capabilities/calls.rs#L21-L24 "No wake is lost")).
When a revoke clears a slot a thread is blocked through, that thread runs
again ([`src/capabilities/core/ipc/cancel.rs:17-18`](../../src/capabilities/core/ipc/cancel.rs#L17-L18 "cancel_gone")),
and when a process ends its table and its IPC state close with it, so
nothing it held or waited on outlives it
([`src/capabilities/core/life.rs:17-19`](../../src/capabilities/core/life.rs#L17-L19 "outlives")).

## Errors

| errno | Cause |
|---|---|
| `EPIPE` | cancelled: the slot waited through emptied, or the thread that owed the reply ended |
| `ETIMEDOUT` | the wait ran out |
| `EAGAIN` | a wait of 0 found nothing, or no receiver was waiting for a capability |
| `EPERM` | the capability lacks the right the call needs, or the program has no powers left ([`src/syscall/contract/cap_table/mk.rs:58`](../../src/syscall/contract/cap_table/mk.rs#L58 "is_valid")) |
| `EALREADY` | the thread still owes a reply |
| `EINVAL` | a handle, kind or landing slot that does not fit, or a message over 64 bytes |
| `EBUSY` | the thread is inside another call |
| `ESRCH` | the caller or the other side has ended |
| `ENOENT` | nothing is held at the handle |
| `ENOMEM` | the kernel had no memory to list the wait or keep the message |
| `EFAULT` | a message, reply or answer buffer could not be read or written |

From `ipc` in [`src/syscall/microkernel/capability/errno_of.rs:46-59`](../../src/syscall/microkernel/capability/errno_of.rs#L46-L59 "OwesReply") and `fail` in [`src/syscall/microkernel/capability/refusal.rs:26-34`](../../src/syscall/microkernel/capability/refusal.rs#L26-L34 "fail"),
the length check of `take` in [`src/syscall/microkernel/capability/message.rs:35-36`](../../src/syscall/microkernel/capability/message.rs#L35-L36 "ERRNO_INVAL"),
and the buffer copies in [`src/syscall/microkernel/capability/message.rs:39-81`](../../src/syscall/microkernel/capability/message.rs#L39-L81 "ERRNO_FAULT").
