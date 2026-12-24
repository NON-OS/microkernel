# Rollback floor authorisation: owner and lockout authorisations, attacks

This page covers the owner and lockout authorisations of the TPM and what each attack on the floor meets now.

## Owner and lockout authorisations

With the pair under policy, only the empty owner and lockout authorisations remain open: with them a party can `TPM2_NV_UndefineSpace` the pair or run `TPM2_Clear` through the lockout hierarchy, and the floor starts again at 0. The interim system call `MkTpmOwner` ([`abi/syscalls.toml:297`](../../abi/syscalls.toml#L297 "MTOW"), [`sys_tpm_owner`](../../src/syscall/microkernel/tpm_owner.rs#L67 "sys_tpm_owner")) closes both. It is removed once the TPM service exists (step 3).

**STATE**, any valid token: bit 0 ownerAuthSet, bit 1 lockoutAuthSet (TPMA_PERMANENT through `TPM2_GetCapability`), bit 2 the protected pair exists and passes the name check ([`word`](../../src/security/tpm/owner/state.rs#L39-L40 "word")).

**SEAL**, refused in this order, each with its own errno ([`seal_call`](../../src/syscall/microkernel/tpm_owner.rs#L84-L123 "seal_call")):

1. The caller is system tier and is one of the disk installers of the kernel: the pid the kernel recorded when it spawned the window installer (`capsule_install`) or the command-line one (`install-cli`) from its embedded image, still alive, whose measurement in the attestation registry is the kernel BLAKE3 of that image ([`installer_measurement`](../../src/userspace/capsule_install/identity.rs#L67 "installer_measurement"), [system tier](../../src/syscall/microkernel/tpm_owner.rs#L78 "is_system")). EACCES.
2. The boot is a live boot ([`blockfs_volume::live`](../../src/fs/blockfs_volume/live.rs#L56 "live"), [`live_rule`](../../src/fs/blockfs_volume/live_rule.rs#L37 "live_rule")). The plan of the disk the block layer chose is read, and each outcome has one answer: a plan gives `Plan::is_live`, true when its volume is empty; a sector without a plan gives true; a disk no kernel driver brought up, on a boot whose loader read the store, gives true; any other error, a disk not ready among them, decides nothing and the plan is read again at the next ask. An install boot never opens the machine volume, so the first caller reads the plan, and the volume open decides by the same rule. The first definite answer stands for the rest of the boot. The kernel writes only the key header (sector 1 of the plan partition, `key_header_io.rs`) and never the plan sector, and the installer writes the disk it installs to; the latch keeps a plan sector that something with raw access to the boot disk rewrites later from changing the answer. This is one of the six gates: a disk forged to read as live still needs the attested identity of the installer, both hierarchies unsealed, the pair name check and the consent of the person. EPERM.
3. Neither authorisation is set. EALREADY; nothing is sent ([`AlreadySealed`](../../src/syscall/microkernel/tpm_owner.rs#L109 "AlreadySealed")).
4. The pair exists and is that of the loader, on the answer of the TPM. ENOENT ([`PairNotOurs`](../../src/syscall/microkernel/tpm_owner.rs#L110 "PairNotOurs")).
5. The call carries the consent flag, which the installers pass only after the person said yes. EINVAL ([`NoConsent`](../../src/syscall/microkernel/tpm_owner.rs#L111 "NoConsent")).
6. The TPM implements `TPM2_SetPrimaryPolicy` (TPM_CAP_COMMANDS). ENOTSUP ([`implements`](../../src/security/tpm/owner/seal.rs#L93 "implements")).

Then, each step only after the last succeeded, none retried ([`seal_with`](../../src/security/tpm/owner/seal.rs#L83-L109 "seal_with")):

1. `TPM2_SetPrimaryPolicy(owner)` to `PolicyCommandCode(TPM2_CreatePrimary)`. Every key the kernel derives (the volume keys, the device secret, the local build identity) comes from `TPM2_CreatePrimary` under the owner hierarchy. Once the authValue of the owner is set, the kernel creates that primary through a policy session that reaches this digest ([`owner_policy`](../../src/security/tpm/machine_key/primary.rs#L54 "owner_policy")). The seed and templates are unchanged, so every key keeps its value, and no other owner command is opened.
2. A probe key derived through the empty password and again through that policy. The two must be the same bytes, or SEAL stops with the TPM still unsealed ([`agreed`](../../src/security/tpm/owner/seal.rs#L101-L106 "agreed")).
3. The authValue of the owner, those of then the lockout: each 32 bytes from the RNG of the kernel, sent once and wiped. Nobody holds them afterwards ([`seal_one`](../../src/security/tpm/owner/seal.rs#L151-L157 "seal_one")).

A stop returns EIO and writes the steps done to the word of the caller ([`copy_to_user`](../../src/syscall/microkernel/tpm_owner.rs#L98 "copy_to_user")). The kernel logs `tpm: owner and lockout sealed by <installer measurement prefix>` on success ([log](../../src/syscall/microkernel/tpm_owner.rs#L104 "tpm")). The new authValue crosses the TPM bus in the clear during SEAL, as TPM 2.0 allows with an unsalted session.

**The question.** Each installer asks before it calls SEAL, after a good install and never on an update. The window installer shows its own screen, and the command line asks at the console. Both say that NØNOS will take ownership of this TPM, that another system will then need a TPM clear in the firmware to use it, and that a clear will not lower the rollback protection of NØNOS because the record of the disk restores it. Only Y in the window, or a typed `yes` at the console, passes the consent flag; `--yes` on the command line never answers it.

The seal waits for that answer because owning the TPM shuts out any other system on the machine until a firmware clear. A person who says no leaves the owner password empty. The pair stays under the release policy, so nobody else raises the floor or rewrites the base, and deleting the base now stops the boot instead of starting the floor again (above).

**What still needs owner authorisation after SEAL.** Each owner-authorised command in the tree:

| Command | Where | After SEAL |
|---|---|---|
| CreatePrimary, derived keys | `machine_key/primary.rs`, `device_secret/authorized.rs` | through the owner policy |
| LoadExternal under the owner hierarchy | `device_secret/command.rs`, loader `tpm_nv/policy_cmd.rs` | needs no authorisation |
| NV_DefineSpace of the protected pair | loader `tpm_nv/floor_seq.rs` | only when the pair is absent, which after SEAL takes a firmware clear, and a clear empties the owner authorisation again |
| NV_DefineSpace of the legacy self-test counter | loader `tpm_nv/selftest.rs` | only when the index is absent; it now reads first |
| NV_Read of an EK certificate under owner authorisation | `enroll/nv_public.rs` | fails; taken only when the index lacks AUTHREAD |
| NV_Increment, NV_Write, NV_WriteLock of the pair | loader `tpm_nv/pair_cmd.rs` | the release policy, unchanged |

**Who can reach the TPM.** NØNOS userland sends the TPM nothing itself: the kernel maps the TPM register window and builds every command (`src/security/tpm`), and every authorisation it sends is fixed, an empty password or a policy session with an empty HMAC, never a value a caller supplies. No system call makes the kernel create an object or index under the authValue of a caller. The TPM register window is also refused to every capsule: the ACPI region rule counts it among the hardware of the kernel itself ([`Hardware::Tpm`](../../src/hardware/broker/acpi/kernel/hardware.rs#L65 "Tpm")), so neither an OperationRegion nor a platform device the ACPI capsule describes can reach it, and the MMIO grant path refuses it whatever device names it ([`push`](../../src/hardware/broker/mmio/forbidden_tpm.rs#L27 "push")). NKA-2026-006 found both paths admitting it.

**Dictionary-attack lockout.** The derived primaries (attributes `0x00040032`) and the attestation key (`0x00050072`) leave noDA clear, so both are DA-protected; their templates are unchanged, since a changed attribute changes the keys and the enrolments made with the AK. On swtpm (MAX_AUTH_FAIL 3, LOCKOUT_INTERVAL and LOCKOUT_RECOVERY 1000 s) a lockout leaves the derivation working with the same bytes, since its policy checks no authValue, and refuses the attestation key with `TPM_RC_LOCKOUT` (`da_lockout_tests.rs`). After SEAL nobody holds lockoutAuth, so a lockout ends only with time. Since no NØNOS capsule can send the TPM a failing authorisation, the party that can do this is another operating system on the same machine (adversary A3), which can lock the attestation key out again and again. A3 can already clear the TPM from the firmware, so this exposes nothing new; it stops attestation, quotes and enrolment signing while it lasts.

## What each attack meets now

| Attack | Party | Result |
|---|---|---|
| Raise with `NV_Increment` | any program on the TPM | refused: no approved policy for its PCR 4 |
| Rewrite the base with `NV_Write` | any program on the TPM | refused, the same way, and the base is write-locked once set |
| Squat an index before the loader defines it | any program on the TPM | refused by the name check; the name of the loader unwritten is adopted |
| Undefine the pair under the empty owner password | any program on the TPM | succeeds before SEAL; the shadow then holds the floor |
| Undefine the pair after SEAL | any program on the TPM | refused |
| `TPM2_Clear` through lockout after SEAL | any program on the TPM | refused |
| `TPM2_Clear` through the platform (firmware menu) | someone at the machine | succeeds; the shadow holds the floor |
| Clear the TPM and rewrite the shadow | someone at the machine with the disk | succeeds; the floor starts at 0 |
