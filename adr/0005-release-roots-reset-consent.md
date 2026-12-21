# ADR 0005, consent: who asks for a reset, what the user sees, and what is erased

**Status:** proposed, 2026-12-11. Part of [ADR 0005](0005-release-roots-reset.md). Everything under a heading marked proposed describes code that does not exist; statements about the tree cite a line.

## What the reset rests on today

A widening is approved only by a code the kernel draws on its consent strip and the user types back on a keyboard the kernel holds while the code is shown; the key events of every other poster are dropped ([`src/security/workbench/ask/mod.rs:17-33`](../src/security/workbench/ask/mod.rs#L17-L33 "rule::answer::route")). The kernel does not trust the desktop shell for this ([`src/security/workbench/consent.rs:27-30`](../src/security/workbench/consent.rs#L27-L30 "desktop shell")). The one value that carries an approval, `Consent`, is made only where an answered ask is applied ([`src/security/workbench/consent.rs:34-40`](../src/security/workbench/consent.rs#L34-L40 "typed_back")), and an enrol takes one ([`src/security/dev_roots/release.rs:101`](../src/security/dev_roots/release.rs#L101 "enrol_release")). An ask that lapses or is answered wrong makes the next one wait, doubling from a second to five minutes ([`src/security/workbench/ask/mod.rs:35-41`](../src/security/workbench/ask/mod.rs#L35-L41 "doubling")).

The reset reuses all of this. It adds no new path for a code and no new way to approve.

## Who can ask (proposed)

- **The caller.** Only the process that owns the `desktop_shell` endpoint may make `ASK_RESET_ROOTS`, `APPLY_RESET_ROOTS` and `ROOTS_STATE`, by the same `caller_for` check every operation of the call makes ([`src/syscall/microkernel/workbench_consent/ops.rs:47-57`](../src/syscall/microkernel/workbench_consent/ops.rs#L47-L57 "caller_for")). The keyring, which restores the list, the store, which enrols a root, and Settings, which removes one, may not ask for a reset.
- **The state.** The ask is taken only when the bytes the keyring handed to `RESTORE_ROOTS` this boot failed their seal or their shape, or were of the wrong length. Before a restore, after a good one, after a clash, with an epoch counter that could not be read and on a machine with no key it is refused with the errno the [states page](0005-release-roots-reset-states.md) gives, and nothing is shown.
- **Once a boot.** A second reset in one boot is refused (`EALREADY`): the first one already left a good list.
- **Its own collection.** Only `APPLY_RESET_ROOTS` collects a reset ticket, and it collects nothing else; `APPLY` (5) refuses one ([states](0005-release-roots-reset-states.md)).
- **The shell gate.** The lock screen offers the reset as one line, "Release roots could not be loaded", under the passphrase field. Choosing it asks for the passphrase first and sends it to the keyring check as the lock screen does ([`userland/capsule_desktop_shell/docs/lock_and_trust.md:14-17`](../userland/capsule_desktop_shell/docs/lock_and_trust.md#L14-L17 "OP_LOCK_CHECK")). Only a right passphrase makes the shell call `ASK_RESET_ROOTS`. This keeps a passer-by at a locked machine from erasing a record that a firmware revert could have brought back. It is a rule of the shell: the kernel never sees the passphrase and does not count on this step.

## What the kernel can attest

The kernel never reads the disk. `RESTORE_ROOTS` belongs to the keyring ([`src/syscall/microkernel/workbench_consent/ops.rs:53`](../src/syscall/microkernel/workbench_consent/ops.rs#L53 "keyring")), which hands in, unread, the bytes the shell read from the disk ([`userland/capsule_keyring/src/roots/serve.rs:57-60`](../userland/capsule_keyring/src/roots/serve.rs#L57-L60 "mk_restore_release_roots")); the kernel checks any 1021 bytes it is given and refuses every other length ([`src/syscall/microkernel/workbench_consent/roots.rs:91-101`](../src/syscall/microkernel/workbench_consent/roots.rs#L91-L101 "SEALED_LEN")). What the kernel knows is what it did with those bytes: they failed their seal, or their shape, or had the wrong length. It does not know that they were the kept record. A compromised shell, or keyring, that hands garbage can therefore get a reset offered while a good record sits on disk, and where the reset is final it makes that record and every copy of it fail for good. The design accepts this trust in the keyring and the shell, which already hold the one restore of the boot, and bounds it three ways: the strip says what the kernel saw and names the keyring as the source of the bytes; the person must type the code; and the shell gate asks the passphrase first. The review decides whether that is enough (open question 3 of the [first page](0005-release-roots-reset.md)).

## What the strip shows (proposed)

One line in the words of the kernel. Every part of it is something the kernel did or will do; the reason says what the kernel saw of the bytes the keyring gave, not that they were the kept record:

```
Reset release roots: <why>. Clears <n> enrolled since; every list sealed before stops working
```

- `<why>` is one of "the list the keyring gave this boot failed its seal", "the list the keyring gave this boot is out of shape", "the list the keyring gave this boot has the wrong length", from the reason the restore recorded.
- `<n>` is the count of release roots the table holds at the ask: those the user enrolled this boot after the refusal. The reset clears them from the table.
- When the reset would not be final (bit 16, [rollback](0005-release-roots-reset-rollback.md)), the line ends instead with "lists sealed before still work".

The line says nothing about the record on disk: the kernel does not remove it. The shell withdraws it and writes the new list, and a shell that does not leaves the old record in place; where the reset was final, that record fails its seal on every later boot, and where it was not, it still restores, as the line said.

The longest line fits the 160 bytes a strip line holds ([`src/security/workbench/strip_line.rs:25`](../src/security/workbench/strip_line.rs#L25 "LINE_MAX")); the plan holds it with a test, as the enrol words are held ([`src/security/workbench/ask/enrol_words.rs:32`](../src/security/workbench/ask/enrol_words.rs#L32 "WORDS")). The line cannot say which roots the bad list held: the kernel never read them. A seal failure gets one more line on the lock screen, drawn by the shell: "A firmware or kernel change can cause this; reverting it may bring the roots back."

## What proves presence

The code, and only the code. It is drawn by the kernel on the strip, never written to serial, the log tail or a process, and typed on a keyboard driver the kernel spawned ([`src/security/workbench/ask/mod.rs:24-33`](../src/security/workbench/ask/mod.rs#L24-L33 "rule::answer::route")). A shell that asks without a person gets a ticket it cannot redeem: the answer is `EINPROGRESS` until the ask lapses after a minute, then `ENOENT`, and the next ask waits. There is no other trigger: no boot flag, no file, no operation of the keyring or the store, and no timer resets the list.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant U as User
    participant S as Desktop shell
    participant K as Keyring
    participant N as Kernel
    S->>N: ROOTS_STATE
    N-->>S: refused, reason
    U->>S: chooses reset, types passphrase
    S->>K: OP_LOCK_CHECK
    K-->>S: right
    S->>N: ASK_RESET_ROOTS
    N-->>U: strip line and code
    U->>N: code on the kernel keyboard
    S->>N: APPLY_RESET_ROOTS (ticket, out)
    N-->>S: 1, table cleared, empty list sealed under the epoch
    S->>S: withdraw old record, persist new one
```

## What is erased (proposed)

| Erased | How |
|---|---|
| The kept list on disk | By the shell, not the kernel: it withdraws the old record and writes the empty list the kernel sealed, withdrawing first since the old length may differ ([`userland/capsule_vfs/src/server/handlers/store_persist.rs:65-66`](../userland/capsule_vfs/src/server/handlers/store_persist.rs#L65-L66 "Withdraw")) |
| Every copy of an earlier list | Not touched; after a final reset none checks again, since the seal label carries the advanced epoch. After a reset that is not final they still check, as the strip said |
| Release roots enrolled this boot | Removed from the table one by one with `remove_pinned`, each recorded as a removal ([`src/security/dev_roots/table.rs:106`](../src/security/dev_roots/table.rs#L106 "remove_pinned")) |
| Cached admissions | Forgotten, as after every change of roots ([`src/security/admission_cache/mod.rs:57`](../src/security/admission_cache/mod.rs#L57 "forget_all")) |

The factory list is the empty list: the root table starts with no slot used ([`src/security/dev_roots/table.rs:45-47`](../src/security/dev_roots/table.rs#L45-L47 "EMPTY"), [`userland/kernel_proofs/src/security/release_roots/table_tests.rs:34`](../userland/kernel_proofs/src/security/release_roots/table_tests.rs#L34 "starts empty")), and outside a restore a release root enters the table only by an enrol the strip approved ([`src/security/dev_roots/release.rs:101-103`](../src/security/dev_roots/release.rs#L101-L103 "insert_pinned")).

## What is kept

| Kept | Why it is untouched |
|---|---|
| Console roots of this boot | Whole roots, never removed by the pinned call ([`src/security/dev_roots/table.rs:98`](../src/security/dev_roots/table.rs#L98 "remove")) |
| The local root and its token | Its own record and its own restore ([`src/security/dev_roots/local.rs:44`](../src/security/dev_roots/local.rs#L44 "restore_local_root")) |
| The passphrase verifier at `/nonos/lock/record` | A separate record the shell keeps ([`userland/capsule_desktop_shell/src/server/lock/keep.rs:29`](../userland/capsule_desktop_shell/src/server/lock/keep.rs#L29 "PATH")) |
| Installed apps and their files | A release start of one fails until its root is enrolled again; nothing is deleted |
| Workbenches and their grants | Not roots |
| The machine key and every other kernel label | Only the label of the kept list changes, by its epoch suffix |
| The rollback pair of the loader | Never read or written by the reset |
| The audit log | Gains one line for the ask, one for the answer and one for each root removed |
