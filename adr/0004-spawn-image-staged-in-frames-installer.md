# ADR 0004: the installer as a deputy

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status accepted
with conditions after the third security review. It answers
N1 of the [third review](0004-spawn-image-staged-in-frames-review-3.md).

Since this page was written, the pending-reply code it read was rewritten around
the `served` token of each queue ([`served.rs:30`](../src/syscall/microkernel/ipc/pending_reply/served.rs#L30 "dequeued")):
`last_served`, `record_served`, `SERVED_SLOTS` and `resolve_on_behalf_of`
are gone, and a cite to them names the file and line as reviewed, with no
link.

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
request, out of the broker share and unrated, ahead of every install and launch.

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
   The installer weighs no installed caps before the read: `MkCapsOf`
   answers one of two rights and never a mask
   ([`rule.rs:17`](../src/syscall/microkernel/caps_of/rule.rs#L17 "one right"),
   [`rule.rs:30`](../src/syscall/microkernel/caps_of/rule.rs#L30 "ASKABLE")),
   and this record adds none to it: the kernel bound at the load refuses
   caps past the parent
   ([`bound.rs:71`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L71 "missing")),
   and rule 3 holds the read before it.
3. **One budget for every sender that is not a launcher.** The installer
   keeps one count, (second, bytes), for all of them together, keyed on
   no pid: at most `LOAD_BUDGET` = 32 MiB of the four files read in any
   second. With the budget of the second spent, a load is EAGAIN before
   any vfs call; one whose four lengths do not fit the rest of it is
   EAGAIN before any read. A launcher is not charged, and no table of
   senders fills. The limit: senders that are not launchers share the one
   budget, so one can make another wait (EAGAIN); none makes a launcher
   wait on more than that budget.
4. **The kernel charges the parent it can bind to the request.** The
   class, the share, the account and the rate of a broker call are those
   of its attested parent: broker when the parent holds SpawnWindow,
   spawn when it holds ProcessSpawn, open otherwise (bounds page). For a
   staged call `attest` gains two checks it lacks today
   ([`src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs:49`](../src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs#L49 "attest"),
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

[`MAX_ARTIFACT`](../userland/capsule_installer/src/server/handlers/load_by_name/artifacts.rs#L26 "MAX_ARTIFACT")
becomes the broker bound for a launcher, `OPEN_BYTES_MAX` for any other.

## How long a launcher waits

The installer serves its queue in order (`runner.rs:28`, above) and
cannot move a launcher ahead. At most 64 calls wait on one service,
8 from one caller
([`share.rs:29`](../src/syscall/microkernel/ipc/pending_reply/share.rs#L29 "MAX_PER_SERVICE")),
so a queued launch or `pkg_commit` waits behind at most 63 requests,
which together make the installer read at most `LOAD_BUDGET` in each
second they take, the rest refused with no read. That bound, not "no
delay", is the claim. Getting into the queue is not changed here: the
share of a caller is keyed by its thread pid
([`push.rs:46`](../src/syscall/microkernel/ipc/pending_reply/push.rs#L46 "mine")),
so one application holding IPC alone, with eight threads, can fill the
64 places, and then a launcher gets EBUSY as from any service today.
Places kept for launchers are open, for a later record.

## What a toolchain meets in the first release

A program over 16 MiB is started by the person through a launcher.
`go build` starting `compile.elf` by itself is refused EPERM by rule 1
until a later record raises the spawn class. The guest job of the first
release is the Terminal starting `compile.elf` through the installer.

## Tests

| New file | What it proves |
|---|---|
| `installer_proofs/tests/handlers_host/load_gate_tests.rs` | host: a sender without SpawnWindow asking for an image of 30 MiB is EPERM with no read; with the budget spent a load is EAGAIN with no vfs call; loads of 16 MiB from 64 senders read at most 32 MiB in a second; a launcher is never charged |
| `capsule_attack/src/load_flood.rs` | booted: an open application with 7 children, 8 calls each, sends `OP_LOAD_BY_NAME` for a capsule of 16 MiB that it may load, the costly path, for 30 s, while the shell commits a package; the commit completes within 2 s and the installer reads at most 32 MiB a second |
| `kernel_proofs/src/stage_books/parent_class_tests.rs` | a broker call for a parent without SpawnWindow is charged to its open or spawn class and account, never the broker share; a parent started after the stamped time, or one the broker owes no reply for the request it took last, is EPERM; C1 cases (a) to (c) of the fourth review |
| `kernel_proofs/src/ipc_reply_token/redirect_tests.rs`, extended | C1: a receive by pid server + 1024 between the dequeue of the server and its reply leaves the reply paired with its call; a kernel-sender dequeue sets `served` to 0, so the next reply pairs nothing; `pop` sets it to 0 |
| `capsule_attack/src/served_alias.rs` | booted, C1: a thread whose tid is the pid of the installer modulo 1024 receives in a loop for 30 s; shell launches through the installer still succeed, no EPERM, no lost reply |
| `kernel_proofs/src/syscall/microkernel/caps_of/tests.rs`, kept | `ASKABLE` is still the two bits, any other bit EINVAL |
