# ADR 0005, rollback: why an older good list is refused after a reset

**Status:** proposed, 2026-12-11. Part of [ADR 0005](0005-release-roots-reset.md). The counter, its policy, the label and the checks below are proposed; statements about the tree cite a line, and statements about the TPM name the part of the TPM 2.0 library specification they come from.

## The problem in the tree today

Every list the kernel seals on one machine is sealed under one label and one key ([`src/security/dev_roots/sealed.rs:50-53`](../src/security/dev_roots/sealed.rs#L50-L53 "derive_for_kernel")). The generation inside a list orders lists of one boot, and a restore lifts the counter to it ([`src/security/dev_roots/sealed_rule.rs:47-55`](../src/security/dev_roots/sealed_rule.rs#L47-L55 "after_restore")), but no generation is kept anywhere the next boot can read without the record itself. So every list ever sealed on the machine, under the same PCR values, restores. Two consequences:

- A copy of the record made before a removal in Settings brings the removed root back. So does the record already on the disk whenever the list sealed after the removal never reaches the disk: a boot that keeps nothing, a write or persist that fails, a store the shell may not write to, a shell or keyring restarted this boot, or power lost before the new list is persisted. Open question 6 of the [first page](0005-release-roots-reset.md) lists each case with the line it rests on.
- A reset that only wrote an empty list would be undone by copying back any older record.

The first is open question 6 of the [first page](0005-release-roots-reset.md); each root a restore loads is recorded as `restored` ([`src/security/dev_roots/restore.rs:96-98`](../src/security/dev_roots/restore.rs#L96-L98 "RESTORED")), so it is seen, not refused. Where the shell sees that a removal has not reached the disk it says so on screen: "A removed root returns at restart until saved" ([`userland/capsule_desktop_shell/src/state/roots/toast.rs:29`](../userland/capsule_desktop_shell/src/state/roots/toast.rs#L29 "REMOVAL_WAITS")). The second would make the reset pointless, so a final reset has to make older lists fail.

## The decision

**Across a final reset, an older list is refused.** Proposed: a reset epoch, one TPM counter the kernel reads at boot and advances on each final reset, and the epoch inside the label the seal key is derived under:

- epoch 0, the counter absent or never incremented: the label `dev_roots/release_list`, byte for byte the label of today, so every list kept now still checks;
- epoch `e` above 0: that label followed by `e` as eight bytes little-endian.

A list sealed under epoch `e` is checked under the key of the current epoch only. Once the counter moves past `e`, the HMAC no longer matches and the restore answers `Refused(Seal)`, the same as any damaged list. No list carries the epoch in clear, so none can claim a later one, and no key or epoch is accepted from userland.

**Inside an epoch, an older list is taken, as today.** Reasons:

- Every list a kernel of this machine sealed holds only roots the user approved on the strip at some time; an older list never adds a root nobody approved.
- Refusing it needs a counter write on every enrol and every removal. Each increment is an NV write, which a TPM may rate-limit (TPM 2.0 Part 1, NV rate limiting), and an enrol is a common action.
- The reset itself never offers "the last good list": it offers the factory list only, because the kernel cannot tell an older good list from a replayed one.

The planned fix for the removal case is to advance the epoch on `REMOVE_ROOT` as well, which the user does rarely (open question 6 of the [first page](0005-release-roots-reset.md)). Until it is built, a removal lasts until an older copy of `/nonos/lock/release-roots.sealed` is put back on the disk, the shell is compromised, or the list sealed after it fails to reach the disk in one of the cases above.

## The counter (proposed)

| Property | Proposed value | Why |
|---|---|---|
| Type | an NV counter, attributes COUNTER, POLICYWRITE, AUTHREAD, NO_DA, as the floor counter ([`src/security/tpm/owner/pair_names.rs:39`](../src/security/tpm/owner/pair_names.rs#L39 "COUNTER_ATTRIBUTES")) | it only goes up, and a TPM starts a new counter above every counter it ever held ([`src/security/tpm/boot_reads/floor.rs:25-26`](../src/security/tpm/boot_reads/floor.rs#L25-L26 "counter")) |
| Index | one in the owner range, chosen in review | not `0x01000022` or `0x01000023`, the pair of the loader ([`src/security/tpm/boot_reads/floor.rs:37-38`](../src/security/tpm/boot_reads/floor.rs#L37-L38 "ROLLBACK_INDEX")) |
| authPolicy | `PolicyAuthorize` by the release policy key under its own ref, `NONOS-ROOTS-EPOCH-v1`, built as the floor policy is under `FLOOR_REF` ([`src/security/tpm/owner/pair_names.rs:45-57`](../src/security/tpm/owner/pair_names.rs#L45-L57 "auth_policy")) | an approval signed for the floor never authorizes the epoch, nor the reverse |
| Approved policy | `PolicyCommandCode(TPM2_NV_Increment)` then `PolicyPCR` over PCR 4, one approval for each PCR 4 the release supports, as the floor approvals are signed ([rollback floor authorisation](../docs/security/rollback-floor-authorisation.md)) | PCR 4 is measured by the firmware before any system runs: it shows that the enrolled loader ran |
| Defined by | the loader, beside the floor pair, while the owner authorization is empty; owner step 1 of the [first page](0005-release-roots-reset.md) | defining needs the owner authorization (TPM 2.0 Part 3, `TPM2_NV_DefineSpace`) |
| Read | `TPM2_NV_ReadPublic`, its public area and name held to the definition with the release key name, as `is_ours` holds the pair ([`src/security/tpm/owner/pair_names.rs:78`](../src/security/tpm/owner/pair_names.rs#L78 "is_ours")); then `TPM2_NV_Read` with the empty password, which AUTHREAD allows, eight bytes as the floor is read ([`src/security/tpm/boot_reads/floor.rs:44-60`](../src/security/tpm/boot_reads/floor.rs#L44-L60 "TPM_RC_NV_UNINITIALIZED")) | the floor read trusts the loader to have checked the public areas; this read checks them itself |
| Increment | in the kernel only, from `reset` alone: a policy session, the two policy commands, the signature checked with `VerifySignature`, `PolicyAuthorize`, then `TPM2_NV_Increment`; the kernel already runs `PolicyAuthorize` for the device secret ([`src/security/tpm/device_secret/authorized.rs:36`](../src/security/tpm/device_secret/authorized.rs#L36 "under_session")) | |
| Approvals | shipped by the release as `epoch.approval` beside `floor.approval` and handed to the kernel as a module, as `floor.approval` is ([`src/boot/handoff/types/floor_approval.rs:18-19`](../src/boot/handoff/types/floor_approval.rs#L18-L19 "MODULE_KIND_FLOOR_APPROVAL")) | an owner step of the release |

Who can move it:

| Party | Increment | Why |
|---|---|---|
| The kernel, on an approved reset | yes, on a PCR 4 an approval covers | the one caller; the TPM register window is refused to every capsule ([`src/hardware/broker/mmio/forbidden_tpm.rs:27`](../src/hardware/broker/mmio/forbidden_tpm.rs#L27 "push")) |
| A capsule | no | it cannot send the TPM a command |
| Another system or loader, a live USB stick for one | no | it runs with another PCR 4, and a firmware measurement cannot be replayed from inside the system |
| The kernel after a kernel update | yes | the policy names PCR 4, the loader, not PCR 9, the kernel |
| The kernel after a loader update | yes once the release ships approvals for the new PCR 4, as it must for the floor | until then the reset is not final, and the strip says so |

## Reading the epoch, and what each answer means

The kernel reads the epoch once a boot, before the first restore or seal, and fixes bit 16 of the state then. It never falls back to epoch 0 on an error.

| The TPM answers | Owner sealed | Epoch | Restore | A reset is final |
|---|---|---|---|---|
| a read error, from either command or from the owner state | any | none | refused, `Refused(Epoch)` | no reset (`ENODEV`) |
| an index at the handle that is not the definition | any | none | refused, `Refused(Epoch)` | no reset (`ENODEV`) |
| the definition, never incremented | any | 0 | as today | when sealed and an approval covers this PCR 4 |
| the definition, value `v` | any | `v` | under `label(v)` | when sealed and an approval covers this PCR 4 |
| no index at the handle | yes | 0 | as today | never |
| no index at the handle | no | 0 | as today | never |

Why an absent counter on a sealed machine is no hole. Undefining an owner index needs the owner authorization (TPM 2.0 Part 3, `TPM2_NV_UndefineSpace`), an owner index cannot carry POLICY_DELETE, and after `SEAL` nobody holds the owner authorization ([`src/security/tpm/owner/mod.rs:17-21`](../src/security/tpm/owner/mod.rs#L17-L21 "SEAL")). So on a sealed machine an absent counter was never defined: the machine was sealed before it existed, and no reset there was ever final. A TPM clear from the firmware ends the seal and changes every key, so every list fails anyway.

Why a reset is never final while the owner is not sealed. With the empty owner authorization any system on the machine can undefine the counter; the loader then defines it again, never incremented, and the epoch reads 0, so lists sealed under epoch 0 check again. Lists sealed under a later epoch do not. The rollback floor has the same gap before the seal, for the same reason (the [rollback floor authorisation](../docs/security/rollback-floor-authorisation.md) table of who can do what). The strip says so before the code is typed rather than promise what the TPM does not hold.

## What the epoch cannot do

- It does not stop a list being restored on the boot it was sealed on, or on any later boot of the same epoch: that is the case above, inside an epoch.
- It does not survive a TPM clear. A clear removes the counter and changes the seeds, so the machine key changes and every list fails anyway; the user is offered the reset again.
- It does not protect against a kernel that seals what it is told. The design relies on the kernel, as the seal does today.
- It is not a secret. Knowing the epoch gives no key: the key is derived inside the kernel under a kernel label that no syscall can ask for ([`src/security/tpm/machine_key/kernel_label.rs:17-22`](../src/security/tpm/machine_key/kernel_label.rs#L17-L22 "label")).

## Checks the proofs hold

- Epoch 0 gives the exact bytes of the label in `sealed.rs` today.
- Two different epochs never give the same label, and no label passes the length the key derivation takes.
- A list sealed under epoch `e` fails under `e + 1` and every later epoch, and passes under `e`.
- A read error or a foreign index gives `Refused(Epoch)`, never epoch 0; an absent counter is never final.
- The reset advances the epoch before it seals; a failure between the two leaves no list that checks.

The [plan page](0005-release-roots-reset-plan.md) names the test for each.
