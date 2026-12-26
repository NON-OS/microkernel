# ADR 0004, installer: waiting, toolchains and tests

Part of
[the installer as a deputy](0004-spawn-image-staged-in-frames-installer.md) in
ADR 0004: how long a launcher waits in the queue of the installer, what a
toolchain meets in the first release, and the tests.

## How long a launcher waits

The installer serves its queue in order (`runner.rs:29`, cited on the [rule](0004-spawn-image-staged-in-frames-installer-rule.md#what-any-program-could-make-the-installer-do-before-rules-1-to-3) page) and
cannot move a launcher ahead. At most 64 calls wait on one service,
8 from one caller
([`share.rs:29`](../src/syscall/microkernel/ipc/pending_reply/share.rs#L29 "MAX_PER_SERVICE")),
so a queued launch or `pkg_commit` waits behind at most 63 requests,
which together make the installer admit at most one bucket of
`LOAD_BUDGET` and `LOAD_BUDGET` more for each second they take, the rest
refused with no read. That bound, not "no delay", is the claim. Getting into the queue is not changed here: the
share of a caller is keyed by its thread pid
([`src/syscall/microkernel/ipc/pending_reply/push.rs:48`](../src/syscall/microkernel/ipc/pending_reply/push.rs#L48 "mine")),
so one application holding IPC alone, with eight threads, can fill the
64 places, and then a launcher gets EBUSY as from any service today.
Places kept for launchers are open, for a later record.

## What a toolchain meets in the first release

A program over 16 MiB is started by the person through a launcher.
`go build` starting `compile.elf` by itself is refused EPERM by rule 1
until a later record raises the spawn class. The guest job of the first
release is the Terminal starting `compile.elf` through the installer.
A program of a toolchain bundle starts outside the installer, by
`MkToolchainStart` of ADR 0024, which holds at most one broker entry at a
time ([start](0024-toolchains-in-a-verified-region-start-bounds.md#one-broker-entry)),
so a launch through the installer keeps three.

## Tests

| New file | What it proves |
|---|---|
| `installer_proofs/tests/handlers_host/load_gate_tests.rs`, `load_share_tests.rs`, `load_budget_tests.rs` | host: a sender without SpawnWindow asking for an image of 30 MiB is EPERM with no read, as is a set of four costing more than `LOAD_BUDGET`; with the budget spent a load is EAGAIN with no vfs call; loads of 16 MiB from 64 senders at one instant read at most 32 MiB; a launcher is never charged; the bucket refills at `LOAD_BUDGET` a second and never on a clock that goes backward |
| `capsule_attack/src/load_flood.rs` | booted: an open application with 7 children, 8 calls each, sends `OP_LOAD_BY_NAME` for a capsule of 16 MiB that it may load, the costly path, for 30 s, while the shell commits a package; the commit completes within 2 s and the installer reads at most 32 MiB a second |
| `kernel_proofs/src/stage_books/parent_class_tests.rs` | a broker call for a parent without SpawnWindow is charged to its open or spawn class and account, never the broker share; a parent started after the stamped time, or one the broker owes no reply for the request it took last, is EPERM; C1 cases (a) to (c) of the fourth review |
| `kernel_proofs/src/ipc_reply_token/redirect_tests.rs`, extended | C1: a receive by pid server + 1024 between the dequeue of the server and its reply leaves the reply paired with its call; a kernel-sender dequeue sets `served` to 0, so the next reply pairs nothing; `pop` sets it to 0 |
| `capsule_attack/src/served_alias.rs` | booted, C1: a thread whose tid is the pid of the installer modulo 1024 receives in a loop for 30 s; shell launches through the installer still succeed, no EPERM, no lost reply |
| `kernel_proofs/src/syscall/microkernel/caps_of/tests.rs`, kept | `ASKABLE` is still the two bits, any other bit EINVAL |
