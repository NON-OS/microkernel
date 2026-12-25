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
([`src/syscall/microkernel/capability/objects.rs:93-97`](../../src/syscall/microkernel/capability/objects.rs#L93-L97 "badge")).
A server can give each client its own badged copy and tell clients apart by
badge.

## Calls and replies

| Call | Arguments | Behaviour |
|---|---|---|
| `KSND` | `ep, msg, len, cap` | blocks until a receiver takes the message |
| `KCAL` | `ep, msg, len, reply, rlen, cap` | sends, then waits for the one reply; returns its length |
| `KRCV` | `ep, buf, len, info, timeout_ns` | returns the message length, the badge and any capability in `info` |
| `KRPY` | `ep, msg, len, buf, blen, info` | answers the call taken, then receives the next unless `ep` is 0 |

From [`src/syscall/microkernel/capability/endpoint.rs:52-106`](../../src/syscall/microkernel/capability/endpoint.rs#L52-L106 "sys_ep_reply_receive").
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
([`src/syscall/microkernel/capability/endpoint.rs:53-55`](../../src/syscall/microkernel/capability/endpoint.rs#L53-L55 "EAGAIN")).

## Notifications

`KSIG` ORs bits into the word of a notification; `KWAI` takes the pending
bits, clears them and writes them as eight bytes, waiting up to its timeout
([`src/syscall/microkernel/capability/endpoint.rs:115-126`](../../src/syscall/microkernel/capability/endpoint.rs#L115-L126 "sys_ntf_wait")).
Neither call blocks inside the core; a waiting thread sleeps in the
scheduler until a signal comes
([`src/capabilities/core/ipc/notify.rs:17-20`](../../src/capabilities/core/ipc/notify.rs#L17-L20 "signal")).
A signal never blocks the signaller, so a notification suits an interrupt
handler or a producer that must not wait on its consumer.

## Waiting, waking, and endings

A timeout of 0 does not wait, `u64::MAX` waits until the call ends, and any
other value is rounded up to whole milliseconds
([`src/syscall/microkernel/capability/message.rs:96-103`](../../src/syscall/microkernel/capability/message.rs#L96-L103 "deadline")).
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
| `EBADF` | a handle or landing slot past the end of the table |
| `EINVAL` | an object of the wrong kind, a landing slot a capability cannot land in, or a message over 64 bytes |
| `EBUSY` | the thread is inside another call |
| `ESRCH` | the caller or the other side has ended |
| `ENOENT` | nothing is held at the handle |
| `ENOMEM` | the kernel had no memory to list the wait or keep the message |
| `EFAULT` | a message, reply or answer buffer could not be read or written |

From `ipc` in [`src/syscall/microkernel/capability/errno_of.rs:52-63`](../../src/syscall/microkernel/capability/errno_of.rs#L52-L63 "OwesReply") and `fail` in [`src/syscall/microkernel/capability/refusal.rs:26-34`](../../src/syscall/microkernel/capability/refusal.rs#L26-L34 "fail"),
the length check `msg_len` that `take` calls in [`src/syscall/microkernel/capability/args.rs:43-44`](../../src/syscall/microkernel/capability/args.rs#L43-L44 "ERRNO_INVAL"),
and the buffer copies in [`src/syscall/microkernel/capability/message.rs:40-82`](../../src/syscall/microkernel/capability/message.rs#L40-L82 "ERRNO_FAULT").
