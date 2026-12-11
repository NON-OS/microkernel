# ADR 0005, plan: the tests, the proofs and the code changes

**Status:** proposed, 2026-12-11. Part of [ADR 0005](0005-release-roots-reset.md). Nothing on this page is built. Every test is named as it would be written; none has run. A host test is a prediction of what a booted kernel does, not a claim that it does.

## Where the proofs live

The kept list is proved on the host by mounting the files of the kernel into `kernel_proofs`: the rule, the layout, the restore rule and the table ([`userland/kernel_proofs/src/security/release_roots/mod.rs:27-40`](../userland/kernel_proofs/src/security/release_roots/mod.rs#L27-L40 "restore_rule")), with the tests beside them ([`userland/kernel_proofs/src/security/release_roots/sealed_tests.rs:53-75`](../userland/kernel_proofs/src/security/release_roots/sealed_tests.rs#L53-L75 "any_byte_out_of_shape_loads_none_of_the_list")). The operations are proved by reading the dispatch source ([`userland/kernel_proofs/src/workbench_rule/consent_enrol_tests.rs:36-37`](../userland/kernel_proofs/src/workbench_rule/consent_enrol_tests.rs#L36-L37 "RESTORE_ROOTS")). The reset follows the same split: every decision in a pure file the proofs mount, the kernel file around it only calling.

## Code changes, file by file (proposed)

| File | Change |
|---|---|
| `reset_rule.rs`, new in `src/security/dev_roots/` | pure: the `KeptState` codes, `offer(state)` giving the ask or its errno, `label(epoch)` giving the label bytes, `epoch_read(answer, sealed, approved)` giving the epoch or `Refused(Epoch)` and the final flag, and the strip words with their longest line |
| `src/security/dev_roots/sealed_rule.rs` | `decode` returns why it refused, which is always shape; it stays at or under 125 lines, or the reason moves into its own file |
| `src/security/dev_roots/sealed.rs`, `restore.rs`, `restore_rule.rs` | `seal` takes the epoch; `restore_list` reads the epoch first and records the state, and `load` gives the reason as a code beside its words. The state lives in a new `kept_state.rs` |
| `kept_state.rs`, new in `src/security/dev_roots/` | the one state of the boot and its final flag, set once by a restore and once by a reset |
| `reset.rs`, new in `src/security/dev_roots/` | `reset(Consent, final_)`: for a final ticket advance the epoch, then remove every pinned root, forget admissions, seal the empty list at the next generation, record; the only caller of the epoch increment |
| `roots_epoch/`, new in `src/security/tpm/` | `definition.rs`, pure, the public area of the counter under `NONOS-ROOTS-EPOCH-v1`, as `pair_names.rs` holds the pair; `read.rs`, `NV_ReadPublic` held to it, then `NV_Read`; `increment.rs`, the policy session with the approval, through the commands `device_secret` builds |
| `src/boot/handoff/types/`, `src/syscall/microkernel/install_source*.rs` | the module kind for `epoch.approval`, shaped and handed on as `floor.approval` is, so the installers copy it |
| `src/security/workbench/ask/widening.rs` | a `Reset { why, n, final_ }` widening, so the strip line and the code use the one ask path |
| `src/security/workbench/ask/take.rs` | `would_take` gives a reset `offer(state)`, so a reset is never asked for in a state that refuses it |
| `src/security/workbench/ask/describe.rs` | the strip line of a reset, from `reset_rule.rs` |
| `src/security/workbench/ask/apply.rs` | `apply` excludes `Reset` beside `Publish` and `Enrol`; `apply_reset` collects with a filter that takes `Reset` alone, and its arm in `collect` calls `reset` with the `Consent` and the final flag of the ticket |
| `reset.rs`, new in `src/syscall/microkernel/workbench_consent/` | operations 16, 17 and 18 |
| `src/syscall/microkernel/workbench_consent/ops.rs` | the three numbers, `caller_for` gives them `desktop_shell`, a length refused at `RESTORE_ROOTS` kept as `Refused(Length)` |
| `userland/kernel_proofs/src/security/release_roots/` | mounts `reset_rule.rs`; `reset_tests.rs`, `label_tests.rs`, `epoch_tests.rs` |
| `userland/kernel_proofs/src/workbench_rule/` | `consent_reset_tests.rs` |
| `userland/tpm_enroll_proofs/` | the epoch counter on a software TPM, as `floor_release.rs` does for the pair |
| the keeping half of the shell | the lock screen line and the passphrase step |

Owner steps, not in this plan and routed to the owner: the loader definition of the counter, the `SEAL` check that it is the definition, and the release approvals with their gate (open question 1 of the [first page](0005-release-roots-reset.md)).

`Consent` is made in one place ([`src/security/workbench/consent.rs:39-42`](../src/security/workbench/consent.rs#L39-L42 "typed_back")) and spent once; `reset` takes it by value as `enrol_release` does, so no path reaches the reset without an answered ask.

## Host tests (proposed)

In `kernel_proofs`, run with `cargo test` in `userland/kernel_proofs`:

| Test | Holds |
|---|---|
| `reset_is_offered_only_for_a_list_that_failed_itself` | `offer` for every one of the ten states gives the ticket path for seal, shape and length only, and the errno of the states page for the rest |
| `epoch_zero_is_the_label_of_today` | `label(0)` equals the label bytes read from `sealed.rs` by source, so a kept list of today still checks |
| `two_epochs_never_share_a_label` | `label(a) != label(b)` for a sample of pairs including 0, 1 and `u64::MAX`; every label is within the length the derivation takes |
| `a_list_of_one_epoch_fails_under_the_next` | a host HMAC over `encode(..)` under `label(e)` checks under `e` and fails under `e + 1`, `e + 7` and `u64::MAX` |
| `the_reason_follows_the_first_check_that_fails` | a bad seal gives `Seal` whatever the body; a good seal and a wrong magic gives `Shape`, as each case of `any_byte_out_of_shape_loads_none_of_the_list` does |
| `an_unreadable_or_foreign_counter_refuses_the_restore` | `epoch_read` on a read error, an owner state error, or a public area or name that is not the definition gives `Refused(Epoch)` and never epoch 0 |
| `an_absent_counter_is_epoch_zero_and_never_final` | an absent counter gives epoch 0 and the flag set, sealed or not |
| `a_reset_is_final_only_when_sealed_and_approved` | the flag is clear only for the definition read back, a sealed owner and an approval for this PCR 4 |
| `the_epoch_policy_has_its_own_ref` | the authPolicy of the counter differs from that of the floor counter under the same key, so no approval moves both |
| `reset_removes_every_release_root_and_no_whole_one` | on a filled table, the reset sweep leaves the four console roots and no pinned root, as `whole_and_release_roots_are_removed_each_by_their_own_call` does for one root |
| `the_reset_list_is_empty_and_never_lowers_the_generation` | after `k` lists sealed this boot, the list the reset seals decodes with count 0 and generation `k + 1` |
| `the_longest_reset_line_fits_the_strip` | every reason, a count of 12 and either ending fit `LINE_MAX` |
| `a_failed_increment_changes_nothing` | a model of the steps: an increment that fails leaves the state, the table and the epoch as they were |
| `a_reset_that_is_not_final_never_increments` | a model of the steps: a ticket with the flag set never reaches the increment |

In `workbench_rule`:

| Test | Holds |
|---|---|
| `reset_operations_are_numbered_and_owned` | `ASK_RESET_ROOTS` 16, `APPLY_RESET_ROOTS` 17, `ROOTS_STATE` 18, each given `desktop_shell` by `caller_for` |
| `the_reset_takes_a_consent` | the source of `reset` has `Consent` by value and one caller, the apply of an answered ask |
| `no_other_path_moves_the_epoch` | the increment of the counter is named in `reset.rs` and nowhere else under `src/` |
| `the_code_of_a_reset_ask_reaches_the_strip_alone` | the reset ask uses the same screen path as the enrol ask, checked as the screen tests check it |
| `apply_never_collects_a_reset` | the filter of `apply` (op 5) is false for `Reset`, as it is for `Publish` and `Enrol` |
| `apply_reset_collects_a_reset_only` | the filter of `apply_reset` (op 17) is true for `Reset` and false for every other kind |

In `tpm_enroll_proofs`, on a software TPM: the counter defined as the definition passes the name check and one defined otherwise does not; an increment without the policy, or with an approval for another PCR 4 or under the floor ref, is refused; an increment with the approval for the PCR 4 of the TPM succeeds; the definition in the kernel and the one the loader would define agree.

Each of these is shown to fail against a named one-line revert of the code it holds before it lands, and the revert is written in the commit body. The reverts named now: `apply` without `Widening::Reset { .. }` in its exclusion (`apply_never_collects_a_reset`); the filter of `apply_reset` as `|_| true` (`apply_reset_collects_a_reset_only`); `epoch_read` mapping a read error to `Some(0)` (`an_unreadable_or_foreign_counter_refuses_the_restore`); `epoch_read` skipping the name check (the same test); `final_` without the sealed check (`a_reset_is_final_only_when_sealed_and_approved`); `label` ignoring the epoch (`a_list_of_one_epoch_fails_under_the_next`); the reset taking generation 1 (`the_reset_list_is_empty_and_never_lowers_the_generation`).

## Booted run (a guest job, not run here)

On a guest with a software TPM and a store that keeps what is written, the counter defined by the loader, the owner sealed after it, and an epoch approval for the PCR 4 of the guest signed with the development scratch key, as development floor approvals are:

1. Enrol two release roots on the strip; reboot; `ROOTS_STATE` reads `Restored` with count 2.
2. Copy the record aside. Flip one byte of the seal; reboot; `ROOTS_STATE` reads `Refused(Seal)`; the lock screen shows the line.
3. With no code typed, `APPLY_RESET_ROOTS` answers `EINPROGRESS`, then `ENOENT` after a minute; the record on disk is unchanged.
4. Type the passphrase and the code; the answer is 1; reboot; `ROOTS_STATE` reads `Restored` with count 0; the TPM counter reads one more than before.
5. Put the copy from step 2 back; reboot; `ROOTS_STATE` reads `Refused(Seal)`. A copy made before the reset no longer restores.
6. Write a record of 1000 bytes; reboot; `ROOTS_STATE` reads `Refused(Length)`; reset as in step 4.
7. Repeat steps 2 to 5 with the owner authorization not sealed, then with no approval for the PCR 4 of the guest, then on a TPM whose owner was sealed before the counter existed: each time bit 16 of `ROOTS_STATE` is set, the strip line ends with "lists sealed before still work", the counter does not move, and step 5 restores the old copy, as stated.
8. Define an ordinary index at the handle of the counter on a fresh software TPM before the first boot: `ROOTS_STATE` reads `Refused(Epoch)`, `ASK_RESET_ROOTS` answers `ENODEV`, and the record on disk is unchanged.

Expected: each answer above, and the audit log with one line for each ask, answer, removal and reset, and no code and no key in any of them.

## Not in this record

The change to how the kept list survives a kernel update, the per-removal epoch, and the owner steps (the loader definition of the counter, the `SEAL` check and the release approvals) are open questions on the [first page](0005-release-roots-reset.md). Each is its own design if the review wants it.
