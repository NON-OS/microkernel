# ADR 0005: a consented reset of a bad kept list of release roots

**Status:** proposed, 2026-12-11, for security review as a change to the trust path (release roots, the consent strip, the machine key and a TPM counter). None of it is built: this record and its four pages change no code.

How to read it. A sentence about the tree as it stands cites the file and line it rests on. A sentence marked "proposed", or under a heading that says so, describes code that does not exist. A statement about TPM behaviour that comes from the TPM 2.0 library specification says so, and the plan names the run that would hold it.

| Page | What it holds |
|---|---|
| this page | the context, what the code does today, the decision, why, the alternatives, the open questions |
| [consent](0005-release-roots-reset-consent.md) | who can ask, what the strip shows, what proves that a person is at the machine, what is erased and what is kept |
| [states](0005-release-roots-reset-states.md) | the state of the kept list each boot, the three proposed operations, and the errno or value of every step |
| [rollback](0005-release-roots-reset-rollback.md) | why an older good list is refused after a reset, why it is still taken before one, and the counter that tells them apart |
| [plan](0005-release-roots-reset-plan.md) | the host tests, the proofs, the booted run, and the code changes file by file |

## Context

A user enrols a release root from another machine on the consent strip, and Settings removes one. Each change hands back the whole list of release roots sealed under the machine key, for userland to keep, and the list is handed back to the kernel once a boot ([`src/syscall/microkernel/workbench_consent/mod.rs:52-57`](../src/syscall/microkernel/workbench_consent/mod.rs#L52-L57 "RESTORE_ROOTS")).

The parts that exist on main:

- **The layout.** The magic `NDEVREL1`, a generation, a count, and twelve entries of 81 bytes, the unused ones zero ([`src/security/dev_roots/sealed_rule.rs:29`](../src/security/dev_roots/sealed_rule.rs#L29 "MAGIC"), [`:31`](../src/security/dev_roots/sealed_rule.rs#L31 "ENTRY_LEN"), [`:36`](../src/security/dev_roots/sealed_rule.rs#L36 "BODY_LEN")). With the 32-byte seal that is 1021 bytes ([`src/security/dev_roots/sealed.rs:34`](../src/security/dev_roots/sealed.rs#L34 "SEALED_LEN")); the host test holds the body at 17 + 12 * 81 ([`userland/kernel_proofs/src/security/release_roots/sealed_tests.rs:41`](../userland/kernel_proofs/src/security/release_roots/sealed_tests.rs#L41 "BODY_LEN")).
- **The seal.** HMAC-SHA256 under a key the kernel derives for itself with the label `dev_roots/release_list` ([`src/security/dev_roots/sealed.rs:46`](../src/security/dev_roots/sealed.rs#L46 "derive_for_kernel")). A kernel label starts with a zero byte, and the syscall that hands keys to capsules refuses such a label ([`src/security/tpm/machine_key/kernel_label.rs:37`](../src/security/tpm/machine_key/kernel_label.rs#L37 "derive_for_kernel"), [`:45`](../src/security/tpm/machine_key/kernel_label.rs#L45 "is_user_label")). The machine key is bound to PCRs 0, 4, 7 and 9 ([`src/security/tpm/machine_key/pcrs.rs:24`](../src/security/tpm/machine_key/pcrs.rs#L24 "BOUND_PCRS")).
- **The restore.** `restore_list` runs once a boot, checks the seal, then the layout, then that every root fits, and loads all or none ([`src/security/dev_roots/sealed.rs:80-100`](../src/security/dev_roots/sealed.rs#L80-L100 "restore_list")). A refusal is one audit line and `EACCES` ([`src/syscall/microkernel/workbench_consent/roots.rs:38`](../src/syscall/microkernel/workbench_consent/roots.rs#L38 "ERRNO_ACCES")).
- **The keeping half.** The desktop shell is to keep the list at `/nonos/lock/release-roots.sealed`, written by one `OP_STORE_PERSIST`, and to read it back through two keyring operations, 36 (LOAD) and 37 (STATE), shaped as the passphrase verifier operations 34 (`OP_LOCK_LOAD`) and 35 (`OP_LOCK_STATE`) are ([`userland/nonos_lock/src/wire.rs:37-38`](../userland/nonos_lock/src/wire.rs#L37-L38 "OP_LOCK_LOAD")). That half is not on main. This record cites only main, marks every statement about that half as one, and states what it needs of it.

## What the code does today

Five facts decide the design. They come from reading the kernel half on main; the one sentence about the keeping half says so.

1. **A bad list is never loaded, and nothing replaces it.** A list that fails its seal or its layout loads empty and is recorded ([`src/security/dev_roots/sealed.rs:88-90`](../src/security/dev_roots/sealed.rs#L88-L90 "refused")). No operation writes a list except an enrol and a removal ([`src/security/dev_roots/sealed.rs:55-59`](../src/security/dev_roots/sealed.rs#L55-L59 "sealed_list")), and Settings can remove only a root the table holds, which after a refusal is none ([`src/security/dev_roots/release.rs:103-105`](../src/security/dev_roots/release.rs#L103-L105 "remove_pinned")). The only way back is to enrol a new root, whose list then replaces the bad one, and only if the keeper will replace a record it could not load. Of the keeping half, not on main: as specified it replaces the record in place with one of the same length, so a record of the wrong length would never be replaced at all.
2. **The refusal does not say why.** One `Refused` covers a failed seal, an unknown magic and an entry out of shape, and a root that clashes with one already held is the same refusal ([`src/security/dev_roots/sealed.rs:90`](../src/security/dev_roots/sealed.rs#L90 "refused"), [`:100`](../src/security/dev_roots/sealed.rs#L100 "refused")). A screen cannot tell the user whether a reboot, a firmware revert or a reset is the answer.
3. **A seal can fail without any byte being wrong.** The key is bound to firmware, the boot manager, the Secure Boot policy and the kernel hash ([`src/security/tpm/machine_key/pcrs.rs:21-24`](../src/security/tpm/machine_key/pcrs.rs#L21-L24 "BOUND_PCRS")). A list sealed before such a change does not check after it, and may check again once the change is reverted. A reset that erased it at once would lose roots a revert could bring back.
4. **An older good list is taken.** The restore compares the seal and the layout, never the generation against anything kept, and lifts the generation to the one it read ([`src/security/dev_roots/sealed.rs:108-109`](../src/security/dev_roots/sealed.rs#L108-L109 "after_restore")). A copy of the record made before a removal restores the removed root. Nothing in the kernel survives a boot that could tell the two apart.
5. **The first seal after a refusal is generation 1.** The generation lives in memory and starts at 0 each boot ([`src/security/dev_roots/sealed.rs:43`](../src/security/dev_roots/sealed.rs#L43 "GENERATION")); a refused restore never lifts it. A list sealed after a refusal can carry a lower generation than the bad one it replaces.

## Decision

Proposed:

1. The restore records why it refused, as one of five reasons (seal, shape, clash, length, epoch), and a new operation `ROOTS_STATE` reads the state of the kept list for this boot ([states](0005-release-roots-reset-states.md)).
2. Two new operations, `ASK_RESET_ROOTS` and `APPLY_RESET_ROOTS`, made only by the owner of `desktop_shell`, ask the user on the consent strip to reset the kept list to the factory list, which is empty. The ask is offered only when the bytes `app.store` gave this boot failed their seal or their shape, or `app.store` reported a record of the wrong length; never after a good restore, a clash or an unreadable counter. The kernel cannot tell that the bytes it was given were the kept record, so the strip says what the kernel saw and names `app.store` as its source ([consent](0005-release-roots-reset-consent.md)).
3. Presence is proved as for every widening: a code from the kernel generator, shown on the strip alone, typed back on a keyboard the kernel spawned. The shell asks the passphrase of the lock screen first; that is a gate of the shell, and the kernel does not rely on it.
4. A reset epoch is held in a TPM counter whose increment is authorized only by `PolicyAuthorize` under the release policy key, over an approval of `TPM2_NV_Increment` at the PCR 4 of the enrolled loader, the same form the rollback floor pair is written under. An approved reset advances it, clears the release roots of the table, and seals the empty list under a key whose label carries the new epoch, so every list sealed before fails its seal ([rollback](0005-release-roots-reset-rollback.md)).
5. A reset is final only where the counter exists with its exact definition, the owner authorization is sealed, and an approval covers the PCR 4 of this boot. Elsewhere it still clears the table and seals the empty list, and the strip says before the code is typed that lists sealed before still work. A counter that cannot be read, or an index at its handle that is not the definition, refuses the restore and the reset; it never falls back to epoch 0.
6. No key leaves the kernel. The epoch is a public counter; the key stays a kernel label, derived and dropped inside the kernel as today.

## Why

A reset narrows the table, and narrowing needs no code today ([`src/security/workbench/consent.rs:17-25`](../src/security/workbench/consent.rs#L17-L25 "Consent")). The reset still asks for one, for three reasons. It cannot be undone where it is final: the epoch makes every earlier record fail, a backup and a revert included. It erases a record that fact 3 says may be good again after a revert. And a shell that could reset without the person could turn a firmware update into a silent loss of every app from another machine. The same holds for the counter alone: an increment nobody consented to loses every kept list for good, which is why the increment has a policy no other system and no capsule can meet, and one caller in the kernel. The cost of the code is one strip ask on a path the user takes rarely.

## Alternatives considered

| Alternative | Why not |
|---|---|
| Let the keeper delete a bad record and do nothing in the kernel | The next enrol starts at generation 1 and the deleted record can be copied back and restored, so the deletion is not final; the user is never told what was lost. |
| Reset with no code, as a narrowing | A compromised shell could reset at any boot where the seal failed for a transient reason (fact 3). |
| Offer "go back to the last good record" | The kernel cannot tell an older good record from a replayed one (fact 4); the reset offers the factory list only. |
| Keep the reset epoch on disk beside the record | Whoever can write the record can write the epoch; only a counter that cannot go down makes the reset final. |
| Use the rollback pair of the loader | It belongs to the loader and the release signer ([`src/security/tpm/boot_reads/floor.rs:37-38`](../src/security/tpm/boot_reads/floor.rs#L37-L38 "ROLLBACK_INDEX")); a user reset must not move the floor of a release. |
| Authorize the increment with the empty password | Any other system booted on the machine, from a USB stick for one, could increment it and lose every kept list. |
| Authorize it with `PolicyPCR` over the bound PCRs 0, 4, 7 and 9 | PCR 9 is the kernel hash ([`src/security/tpm/machine_key/pcrs.rs:21-24`](../src/security/tpm/machine_key/pcrs.rs#L21-L24 "BOUND_PCRS")): after a kernel update the policy is never met again, and the index cannot be defined again once the owner is sealed, so every reset after an update would fail. |
| Make it writable by the owner only | After the seal nobody holds the owner authorization ([`src/security/tpm/owner/mod.rs:17-21`](../src/security/tpm/owner/mod.rs#L17-L21 "SEAL")), the kernel included. |

## Open questions for the review

1. **Owner steps this record needs and does not take.** Three are owner-only and are routed to the owner: the loader defining the epoch counter beside the floor pair, as it defines that pair while the owner authorization is empty ([`nonos-bootloader/src/security/tpm_nv/pair.rs:89`](../nonos-bootloader/src/security/tpm_nv/pair.rs#L89 "counter_public")); `SEAL` refusing to seal unless the counter is the definition, as its step 4 does for the pair ([`src/syscall/microkernel/tpm_owner.rs:35`](../src/syscall/microkernel/tpm_owner.rs#L35 "pair exists")); and the release signing the epoch approvals and shipping them, as it does `floor.approval`. Until all three exist, no reset is final.
2. **Machines already sealed.** `SEAL` runs once, from a kernel disk installer in a live boot, and is refused once either authorization is set ([`src/syscall/microkernel/tpm_owner.rs:25-37`](../src/syscall/microkernel/tpm_owner.rs#L25-L37 "EALREADY")). A machine sealed before the counter exists can never define it, since a definition needs the owner authorization nobody keeps. On those machines the reset works and is never final, and the strip says so each time. Only a TPM clear from the firmware, which changes every key, and a fresh install end that.
3. **Trust in `app.store`.** The precondition of the ask comes from bytes `app.store` hands to `RESTORE_ROOTS`, and the length report is its word alone. A compromised store and shell together can have a reset offered for a good record, and once the epoch exists such a reset is final. The strip names the store as the source and the person must type the code; the review decides whether that is enough ([consent](0005-release-roots-reset-consent.md)).
4. **A machine without a TPM.** It seals nothing, so it keeps no list and needs no reset (`NoKey`, [`src/security/dev_roots/release.rs:36-37`](../src/security/dev_roots/release.rs#L36-L37 "NoKey")).
5. **A kernel update.** Fact 3 means every kernel update may fail the seal of every kept list. That is a gap of the kept list itself, wider than this record; the reset is the way back, not the fix. The epoch policy does not depend on PCR 9, so a kernel update does not stop a reset.
6. **Removal replay inside an epoch.** Advancing the epoch on every removal from Settings would close it at one TPM increment a removal. The review decides; the [rollback page](0005-release-roots-reset-rollback.md) gives the reasons.
7. **No passphrase set.** Without one there is no lock screen. Proposed: the shell offers the reset in the band where it asks for a passphrase once a boot, with the same strip ask.

## Consequences

The kernel gains three operations on MkWorkbenchConsent, a reason on every refused restore, one TPM counter it checks and reads each boot and increments only on an approved reset, and a label for the seal that carries the epoch, unchanged at epoch 0 so every list kept today still checks. The loader, the seal step and the release gain the owner steps of open question 1. The shell gains one line on the lock screen and one persist that withdraws the old record before it writes the new one. The user loses, on a reset, every release root in the table and, where the reset is final, every copy of an earlier list, and is told which before the code is typed.
