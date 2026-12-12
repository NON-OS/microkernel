# ADR 0004: the installer as a deputy

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status proposed,
revised after the second security review, for a third review. It answers
N1 of the [third review](0004-spawn-image-staged-in-frames-review-3.md).

## What any program can make the installer do today

The installer gates its package ops on the rights of the sender and
leaves the rest open: "Any IPC holder reaches this endpoint"
([`gate.rs:16`](../userland/capsule_installer/src/server/gate.rs#L16 "Any IPC holder")),
and `OP_LOAD_BY_NAME` needs no right
([`gate.rs:41`](../userland/capsule_installer/src/server/gate.rs#L41 "needs"),
[`gate.rs:45`](../userland/capsule_installer/src/server/gate.rs#L45 "None")).
It is one thread serving one request at a time
([`runner.rs:28`](../userland/capsule_installer/src/server/runner.rs#L28 "run")),
and a load reads the four files in full into its own heap
([`load_by_name.rs:56`](../userland/capsule_installer/src/server/handlers/load_by_name.rs#L56 "read"),
[`artifacts.rs:37`](../userland/capsule_installer/src/server/handlers/load_by_name/artifacts.rs#L37 "read"))
before any refusal of the kernel. The child is charged to the sender as
its attested parent
([`bound.rs:69`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L69 "on_behalf_of")),
which can end it and ask again. With the broker bound of 256 MiB, any
program could have the installer read, stage, hash and zero 256 MiB per
request, out of the broker share and unrated, while every install and
launch the person asked for waited in the queue behind it.

## The rule

1. **Large images for a launcher alone.** `OP_LOAD_BY_NAME` of an image
   over `OPEN_BYTES_MAX` is served only for a sender that holds
   SpawnWindow, the right of a launcher: the shell, through which the
   person starts an app, and the Terminal, through what the person types
   (`gate.rs` names both, Admin standing in). The installer asks it with
   `mk_caps_of` as it does today; any other sender gets EPERM before any
   file is read.
2. **Length before bytes.** For a sender that is not a launcher the
   installer asks vfs for the length of the four files first
   ([`stat.rs:24`](../userland/app_skeleton/src/clients/vfs/stat.rs#L24 "stat")),
   and reads each with a cap of its length plus one byte, so a file grown
   since is refused, never read past
   ([`artifacts.rs:58`](../userland/capsule_installer/src/server/handlers/load_by_name/artifacts.rs#L58 "MAX_ARTIFACT")).
   The installer does not weigh installed caps before the read.
   `MkCapsOf` answers one of two rights and never a mask
   ([`rule.rs:17`](../src/syscall/microkernel/caps_of/rule.rs#L17 "one right"),
   [`rule.rs:30`](../src/syscall/microkernel/caps_of/rule.rs#L30 "ASKABLE")),
   and this record adds no bit and no op to it: caps past the parent are
   refused by the kernel bound at the load
   ([`bound.rs:71`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L71 "missing")),
   and the read before that refusal is held by rule 3.
3. **One budget for every sender that is not a launcher.** The installer
   keeps one count, (second, bytes), for all of them together, keyed on
   no pid: at most `LOAD_BUDGET` = 32 MiB of the four files read in any
   second. With the budget of the second spent, a load is EAGAIN before
   any vfs call; one whose four lengths do not fit the rest of it is
   EAGAIN before any read. A launcher is not charged. There is no table
   of senders to fill. The limit: senders that are not launchers share
   the one budget, so one of them can make another wait (EAGAIN); none
   can make a launcher wait on more than that budget.
4. **The kernel charges the parent it can bind to the request.** The
   class, the share, the account and the rate of a broker call are those
   of its attested parent: broker when the parent holds SpawnWindow,
   spawn when it holds ProcessSpawn, open otherwise (bounds page). For a
   staged call `attest` gains two checks it lacks today
   ([`attested_parent.rs:40`](../src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs#L40 "attest"),
   which takes any live pid): the parent started no later than the time
   the kernel stamped on the message, as `MkCapsOf` asks
   ([`rule.rs:50`](../src/syscall/microkernel/caps_of/rule.rs#L50 "started_ms")),
   and the broker owes it a reply: a pending entry of that pid, served
   and not given up
   ([`entry.rs:32`](../src/syscall/microkernel/ipc/pending_reply/entry.rs#L32 "served")),
   whose token is the request the broker took last
   ([`state.rs:54`](../src/syscall/microkernel/ipc/pending_reply/state.rs#L54 "last_served")).
   Else the call is EPERM. So the class follows a sender the kernel
   stamped and is waiting on this very request, never a bare pid, and a
   reused pid is refused. The waiver of a SpawnWindow parent
   ([`bound.rs:38`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L38 "SpawnWindow"))
   is kept: it is the consent of a launcher, and now holds only for a
   launcher whose own call the installer is serving. The limit: the
   installer itself holds SpawnBroker and is trusted to serve that call
   as asked. Rules 1 to 3 spare the installer the read; this rule holds
   when they are skipped.

`MAX_ARTIFACT`
([`artifacts.rs:26`](../userland/capsule_installer/src/server/handlers/load_by_name/artifacts.rs#L26 "MAX_ARTIFACT"))
becomes the broker bound for a launcher and `OPEN_BYTES_MAX` for any
other sender.

## How long a launcher waits

The installer serves its queue in order
([`runner.rs:28`](../userland/capsule_installer/src/server/runner.rs#L28 "run"))
and cannot move a launcher ahead. At most 64 calls wait on one service,
8 from one caller
([`share.rs:29`](../src/syscall/microkernel/ipc/pending_reply/share.rs#L29 "MAX_PER_SERVICE")),
so a queued launch or `pkg_commit` waits behind at most 63 requests,
which together make the installer read at most `LOAD_BUDGET` in each
second they take, the rest refused with no read. That bound, not "no
delay", is the claim. Getting into the queue is not changed here: eight
callers, for example eight children of one program, can fill the 64
places, and then a launcher gets EBUSY as from any service today. Places
kept for launchers are open, for a later record.

## What a toolchain meets in the first release

A program over 16 MiB is started by the person through a launcher.
`go build` starting `compile.elf` by itself is a load for a program that
holds no SpawnWindow, refused EPERM by rule 1, until a later record
raises the spawn class. The guest job of the first release is the
Terminal starting `compile.elf` through the installer.

## Tests

| New file | What it proves |
|---|---|
| `installer_proofs/tests/handlers_host/load_gate_tests.rs` | host: a sender without SpawnWindow asking for an image of 30 MiB is EPERM with no read; with the budget spent a load is EAGAIN with no vfs call; loads of 16 MiB from 64 senders read at most 32 MiB in a second; a launcher is never charged |
| `capsule_attack/src/load_flood.rs` | booted: an open application with 7 children, 8 calls each, sends `OP_LOAD_BY_NAME` for a capsule of 16 MiB that it may load, the costly path, for 30 s, while the shell commits a package; the commit completes within 2 s and the installer reads at most 32 MiB a second |
| `kernel_proofs/src/stage_books/parent_class_tests.rs` | a broker call for a parent without SpawnWindow is charged to its open or spawn class and account, never the broker share; a parent started after the stamped time, or one the broker owes no reply for the request it took last, is EPERM |
| `kernel_proofs/src/syscall/microkernel/caps_of/tests.rs`, kept | `ASKABLE` is still the two bits, any other bit EINVAL |
