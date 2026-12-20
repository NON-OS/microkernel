# Object capabilities

The kernel is moving from one 44-bit capability word per process to
capabilities that name objects. On main the first part of that model runs:
a capability table per process, endpoints and notifications. This page says
what runs, how a program uses it, and what is proved about it. The design
behind it is [the target object model](../architecture/07-target-object-model.md);
the calls still ahead are in [the target system call surface](../architecture/08-target-syscall-surface.md).

## Two models side by side

The capability word still gates every older system call, as
[Capabilities](capabilities.md) describes. The new calls do not read it
directly. The word becomes the class mask of the table of the process: a
capability of class `c` enters the table only while bit `c` of the word is
set (`open_process`, [`src/capabilities/held.rs:48-56`](../../src/capabilities/held.rs#L48-L56 "open_process")).
When the word loses a class, the capabilities of that class leave the table
and a thread blocked through one of them wakes (`set_class_mask`,
[`src/capabilities/held.rs:58-69`](../../src/capabilities/held.rs#L58-L69 "set_class_mask")).
So a signed manifest still sets the ceiling, and the table holds what the
process was given under it.

## One core, extracted and proved

All of it is one pure state machine, `capabilities::core`, written so it can
be extracted to Lean and refined against `Formal.Cap`
([`src/capabilities/core/mod.rs:17-19`](../../src/capabilities/core/mod.rs#L17-L19 "Formal.Cap")).
The running kernel holds its state under one lock that orders after every
other lock ([`src/capabilities/held.rs:17-22`](../../src/capabilities/held.rs#L17-L22 "leaf")),
and every system call below is one step of it.

## Parts

- [The capability table](object-capabilities-table.md): slots, rights,
  badges, copy, mint, move, delete and revoke.
- [Endpoints and notifications](object-capabilities-ipc.md): messages, calls
  and replies, carrying a capability, signals, timeouts and errors.
- [What is proved](object-capabilities-proofs.md): the Lean statements, the
  extracted code they hold for, and what is not yet covered.

## The calls on main

Thirteen calls, numbered in the registry
([`src/syscall/abi/registry/mk2.rs:32-44`](../../src/syscall/abi/registry/mk2.rs#L32-L44 "KCPY")):

| Call | Name | What it does |
|---|---|---|
| `KNEW` | `MkObjNew` | makes an endpoint or a notification |
| `KCPY` | `MkObjCopy` | copies a capability, rights narrowed |
| `KMNT` | `MkObjMint` | copies with a badge set |
| `KMOV` | `MkObjMove` | moves a capability to another slot |
| `KDEL` | `MkObjDelete` | clears a slot |
| `KRVK` | `MkObjRevoke` | clears everything derived from a slot |
| `KIDN` | `MkObjIdentify` | reads kind, rights and badge of a slot |
| `KSND` | `MkEpSend` | sends a message |
| `KCAL` | `MkEpCall` | sends and waits for the reply |
| `KRCV` | `MkEpReceive` | receives a message |
| `KRPY` | `MkEpReplyReceive` | replies, then receives the next |
| `KSIG` | `MkNtfSignal` | sets bits in a notification |
| `KWAI` | `MkNtfWait` | takes the pending bits |

A C or Rust program calls them through the libc wrappers in
`userland/libc/src/caps/endpoint.rs`, which return a negative errno on
refusal ([`userland/libc/src/caps/endpoint.rs:16-22`](../../userland/libc/src/caps/endpoint.rs#L16-L22 "EPIPE")).

## See also

- [Capabilities](capabilities.md): the capability word and the check on
  every older call.
- [Generated reference: object calls](../reference/syscalls-objects.md).
- [Migration plan](../architecture/13-migration-plan.md): how the older
  interface is retired.
