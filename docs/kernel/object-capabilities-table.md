# Object capabilities: the capability table

Every process has one flat table of capability slots. A handle is an index
into that table; the only way a capability reaches another process is to be
carried over an endpoint ([Endpoints and notifications](object-capabilities-ipc.md)).
Every thread of a process works on the one table of the process
([`src/syscall/microkernel/capability/objects.rs:17-22`](../../src/syscall/microkernel/capability/objects.rs#L17-L22 "thread group")).

## Slots

A table has a fixed number of slots, set when the process is created and
never changed; the type allows at most 4,096, and handle 0 is never valid
([`src/capabilities/core/types.rs:26-27`](../../src/capabilities/core/types.rs#L26-L27 "SLOTS")).
Every process gets 64 slots today (`OPEN_SLOTS`,
[`src/capabilities/held.rs:37`](../../src/capabilities/held.rs#L37 "OPEN_SLOTS")),
so it holds at most 63 capabilities. The table opens when the process table
takes the process ([`src/process/core/table/create.rs:117`](../../src/process/core/table/create.rs#L117 "open_process")).
A slot costs 40 bytes, and a revoke walks only real slots
([`src/capabilities/core/types.rs:65-72`](../../src/capabilities/core/types.rs#L65-L72 "40 bytes")).

A capability names an object and carries its kind, its class, its rights,
a badge, the slot it was derived from, and the step at which it was made
(`Cap`, [`src/capabilities/core/types.rs:48-62`](../../src/capabilities/core/types.rs#L48-L62 "Cap")).
The kinds are numbered as in the formal model, from process 0 to verdict
11; today a program makes only endpoints (3) and notifications (4)
([`src/capabilities/core/types.rs:28-34`](../../src/capabilities/core/types.rs#L28-L34 "KIND_ENDPOINT")).

## Making an object

`KNEW` makes an endpoint or a notification and puts its root capability,
with every right of the kind, in an empty slot
([`src/syscall/microkernel/capability/endpoint.rs:42-50`](../../src/syscall/microkernel/capability/endpoint.rs#L42-L50 "sys_obj_new")).
An endpoint root has Send, Receive and Grant; a notification root has
Signal and Wait ([`src/capabilities/core/make_steps.rs:28-31`](../../src/capabilities/core/make_steps.rs#L28-L31 "rights_of")).
Both are made under the IPC class, so a process whose manifest grants no
IPC makes none ([`src/capabilities/core/make.rs:28-30`](../../src/capabilities/core/make.rs#L28-L30 "CLASS_IPC")).

The object pool is shared, so each process may have at most 64 live objects
it made, or 1,024 when its manifest grants RegisterService. An object counts
against its maker until it is freed, even after every capability to it was
handed on ([`src/capabilities/core/quota.rs:17-42`](../../src/capabilities/core/quota.rs#L17-L42 "limit_for")).

## Moving authority between slots

| Call | Rule |
|---|---|
| `KCPY` copy | a derived copy into an empty slot; rights may only shrink |
| `KMNT` mint | a copy that also sets a badge, once, on an endpoint or notification that has none |
| `KMOV` move | the capability moves to an empty slot; its children follow it |
| `KDEL` delete | the slot is cleared; its children hang off its parent |
| `KRVK` revoke | everything derived from the slot, in every table, is cleared; the slot stays |
| `KIDN` identify | writes kind, rights and badge of a slot, 11 bytes; changes nothing |

The rights check refuses any bit the source does not hold, and a badge is
refused on any other kind or on a source that already has one
([`src/capabilities/core/derive.rs:52-66`](../../src/capabilities/core/derive.rs#L52-L66 "AlreadyBadged")).
Move and delete never hide a descendant from a revoke of an ancestor, as in
a mapping database ([`src/capabilities/core/relink.rs:17-20`](../../src/capabilities/core/relink.rs#L17-L20 "mapping database")).
A revoke walks the subtree of the slot in post-order, so its work is the
subtree and not every slot of every table. If the derivation index does not
match the parent links, the index is rebuilt and the walk runs once more; a
second failure is refused, never a panic
([`src/capabilities/core/revoke.rs:18-26`](../../src/capabilities/core/revoke.rs#L18-L26 "post-order")).

Identify needs no right: a badge cannot be set again and every IPC step takes
the badge from the capability, not from the sender, so knowing it gives
nothing ([`src/syscall/microkernel/capability/objects.rs:91-100`](../../src/syscall/microkernel/capability/objects.rs#L91-L100 "cap_identify")).

## Errors

| errno | Cause |
|---|---|
| `ESRCH` | the caller has no table |
| `EBADF` | a handle past the end of the table or one that names no slot, or source and target the same |
| `EINVAL` | rights past 16 bits, or a kind `KNEW` does not make |
| `ENOENT` | the source slot is empty |
| `EBUSY` | the target slot is taken |
| `EPERM` | rights would grow, a second badge, mint on another kind, or a class the table does not admit; for every call, a program with no powers left ([`src/syscall/contract/cap_table/mk.rs:58`](../../src/syscall/contract/cap_table/mk.rs#L58 "is_valid")) |
| `EAGAIN` | the step clock ran out, or the object quota is spent |
| `ENOSPC` | every object index is live |
| `ENOMEM` | the kernel had no memory to take the step |
| `EIO` | the derivation index broke twice |
| `EFAULT` | identify could not write its answer |

From `cap` and `make` in [`src/syscall/microkernel/capability/errno_of.rs:37-81`](../../src/syscall/microkernel/capability/errno_of.rs#L37-L81 "ClassDenied"),
`run` in [`src/syscall/microkernel/capability/objects.rs:46`](../../src/syscall/microkernel/capability/objects.rs#L46 "NoMemory")
and `sys_obj_identify` in [`src/syscall/microkernel/capability/objects.rs:119`](../../src/syscall/microkernel/capability/objects.rs#L119 "ERRNO_FAULT").
