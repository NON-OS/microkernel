# ADR 0004, installer: today and the rule

Part of
[the installer as a deputy](0004-spawn-image-staged-in-frames-installer.md) in
ADR 0004: what any program could make the installer do before rules 1 to 3,
and the rule that bounds it.

## What any program could make the installer do before rules 1 to 3

The installer gates its package ops on the rights of the sender and
leaves the rest open: "Any IPC holder reaches this endpoint"
([`gate.rs:16`](../userland/capsule_installer/src/server/gate.rs#L16 "Any IPC holder")),
and `OP_LOAD_BY_NAME` needs no right
([`gate.rs:43`](../userland/capsule_installer/src/server/gate.rs#L43 "needs"),
[`gate.rs:47`](../userland/capsule_installer/src/server/gate.rs#L47 "None")).
It is one thread serving one request at a time
([`runner.rs:29`](../userland/capsule_installer/src/server/runner.rs#L29 "run")),
and a load reads the four files in full into its own heap
([`load_by_name.rs:70`](../userland/capsule_installer/src/server/handlers/load_by_name.rs#L70 "read"),
[`artifacts.rs:63`](../userland/capsule_installer/src/server/handlers/load_by_name/artifacts.rs#L63 "fn read"))
before any refusal of the kernel. The child is charged to the sender as
its attested parent
([`bound.rs:69`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L69 "on_behalf_of")),
which can end it and ask again. With the broker bound of 256 MiB, any
program could have the installer read, stage, hash and zero 256 MiB per
request, out of the broker share and unrated, ahead of every install and launch.

## The rule

1. **Large images for a launcher alone.** `OP_LOAD_BY_NAME` of an image
   over `OPEN_BYTES_MAX` is served only for a sender that holds
   SpawnWindow, the right of a launcher: the shell, through which the
   person starts an app, and the Terminal, through what the person types
   (`gate.rs` names both). The installer asks it with
   `mk_caps_of` as it does today; any other sender gets EPERM before any
   file is read.
2. **Length before bytes.** For a sender that is not a launcher the
   installer asks vfs for the length of the four files first
   ([`stat.rs:31`](../userland/app_skeleton/src/clients/vfs/stat.rs#L31 "lookup"),
   [`open.rs:43`](../userland/capsule_installer/src/server/handlers/load_by_name/open.rs#L43 "lengths")),
   and reads each with a cap of its length plus one byte, so a file grown
   since is refused, never read past
   ([`artifacts.rs:101`](../userland/capsule_installer/src/server/handlers/load_by_name/artifacts.rs#L101 "checked_add(1)")).
   The installer weighs no installed caps before the read: `MkCapsOf`
   answers one of two rights and never a mask
   ([`rule.rs:17`](../src/syscall/microkernel/caps_of/rule.rs#L17 "one right"),
   [`rule.rs:30`](../src/syscall/microkernel/caps_of/rule.rs#L30 "ASKABLE")),
   and this record adds none to it: the kernel bound at the load refuses
   caps past the parent
   ([`bound.rs:71`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L71 "missing")),
   and rule 3 holds the read before it.
3. **One budget for every sender that is not a launcher.** The installer
   keeps one bucket for all of them together, keyed on no pid: it holds at
   most `LOAD_BUDGET` = 32 MiB of reads of the four files and refills at
   `LOAD_BUDGET` a second, so loads admitted over any T ms cost at most
   `LOAD_BUDGET` times (1 + T / 1000), each charged when it starts. With less left than the 4 bytes any load costs, a
   load is EAGAIN before any vfs call; one whose four lengths, each plus one
   byte, do not fit what is left is EAGAIN before any read; one whose four
   lengths cost more than `LOAD_BUDGET`, which no wait would serve, is EPERM
   before any read. A launcher is not charged, and no table of
   senders fills. The limit: senders that are not launchers share the one
   budget, so one can make another wait (EAGAIN); none makes a launcher
   wait on more than that budget.
4. **The kernel charges the parent it can bind to the request.** The
   class, the share, the account and the rate of a broker call are those
   of its attested parent: broker when the parent holds SpawnWindow,
   spawn when it holds ProcessSpawn, open otherwise (bounds page). For a
   staged call `attest` gains two checks it lacks today
   ([`src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs:52`](../src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs#L52 "attest"),
   which takes any live pid): the parent started no later than the time
   the kernel stamped on the message, as `MkCapsOf` asks
   ([`rule.rs:50`](../src/syscall/microkernel/caps_of/rule.rs#L50 "started_ms")),
   and the broker owes it a reply, read from `PENDING` alone
   ([`src/syscall/microkernel/ipc/pending_reply/state.rs:38`](../src/syscall/microkernel/ipc/pending_reply/state.rs#L38 "PENDING")):
   an entry of the parent, served, not taken and not given up
   ([`entry.rs:32`](../src/syscall/microkernel/ipc/pending_reply/entry.rs#L32 "served")),
   whose token is `served`, a field kept beside the queue of the exact
   pid of the broker. Every dequeue writes it in one hold of `PENDING`:
   the token, or 0 for a kernel sender, for which
   [`src/syscall/microkernel/ipc/pending_reply/mark.rs:31`](../src/syscall/microkernel/ipc/pending_reply/mark.rs#L31 "mark_served")
   skips the hold today. `pop` and `take_for_reply` pair a reply by it
   ([`src/syscall/microkernel/ipc/pending_reply/take_reply.rs:25`](../src/syscall/microkernel/ipc/pending_reply/take_reply.rs#L25 "take_for_reply"),
   `take_reply.rs:30` as reviewed),
   and `pop` sets it to 0. `LAST_SERVED`, indexed by pid modulo 1024
   (`state.rs:45` as reviewed),
   is removed with `record_served`, so a pid that aliases the broker moves
   neither the binding nor a reply (C1, [fourth review](0004-spawn-image-staged-in-frames-review-4.md)).
   Else EPERM, at the start and again at step 11: the class follows a
   stamped sender that waits on this very request, never a bare pid. The
   waiver of a SpawnWindow parent
   ([`bound.rs:38`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L38 "SpawnWindow"))
   is kept, the consent of a launcher whose own call the installer serves,
   trusted under SpawnBroker. Rule 4 holds when rules 1 to 3 are skipped.

[`MAX_ARTIFACT`](../userland/capsule_installer/src/server/handlers/load_by_name/artifacts.rs#L32 "MAX_ARTIFACT")
becomes the broker bound for a launcher, `OPEN_BYTES_MAX` for any other.
