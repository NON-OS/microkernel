# Rollback floor authorisation

Raised by NKA-2026-006. Steps 1 and 2 of the migration are in this tree, the owner seal of step 1 through an interim system call. Steps 3 to 5 come later.

## The problem

The old loader kept the floor in a counter at `0x01000020` with an empty index password and a base at `0x01000021` under the owner hierarchy. The owner authorisation of a TPM is the empty password until someone sets it. Any program that can send TPM commands, such as another operating system booted from removable media, could therefore raise the floor with `TPM2_NV_Increment` and refuse every kernel below it, delete the base so the floor started again at 0, or define the base first with a value of its choosing.

## The protected pair

The loader now keeps the floor in a new pair, both defined under `TPM_RH_OWNER` (`nonos-bootloader/src/security/tpm_nv/pair.rs`):

| index | role | TPMA_NV |
|---|---|---|
| `0x01000022` | counter | `0x02040018`: COUNTER, POLICYWRITE, AUTHREAD, NO_DA |
| `0x01000023` | base | `0x02042008`: ORDINARY, POLICYWRITE, AUTHREAD, WRITEDEFINE, NO_DA |

Neither index has AUTHWRITE, so its empty authValue opens no write. Reads stay authorised by the index with the empty password, as the kernel reads them (`src/security/tpm/boot_reads/floor.rs`).

Both carry the authPolicy

```
authPolicy = H( H(0^32 || TPM_CC_PolicyAuthorize || name(release key)) || FLOOR_REF )
FLOOR_REF  = "NONOS-ROLLBACK-FLOOR-v1"
```

(`auth_policy` in `nonos-bootloader/src/security/tpm_nv/policy_digest.rs`). The release key is the device policy key, P-256, compiled into the loader from `NONOS_DEVICE_POLICY_PUBKEY` (`nonos-bootloader/build.rs`, `stage_floor_policy_key`; `nonos-bootloader/src/security/tpm_nv/policy_key.rs`). A write succeeds only in a policy session that reaches a digest the release key signed. The release signs one approved policy per command and per PCR 4 value:

```
approved = H( H(0^32 || TPM_CC_PolicyCommandCode || cc) || TPM_CC_PolicyPCR || sel(PCR 4) || H(PCR 4) )
signed   = ECDSA-P256( H(approved || FLOOR_REF) )
cc       in { NV_Increment, NV_Write, NV_WriteLock }
```

PCR 4 is the boot manager the firmware ran, which is this loader as the release enrolled it. Another operating system, or another loader, runs with another PCR 4 and cannot satisfy any approval. A loader update changes PCR 4, and the release ships approvals for the new value with it; the indices stay as they are.

For each write the loader starts a policy session, runs PolicyCommandCode and PolicyPCR, reads the digest with PolicyGetDigest, finds the signature of the release for that digest, loads the release key with LoadExternal, checks the signature with VerifySignature, and runs PolicyAuthorize with the ticket (`authorized` in `nonos-bootloader/src/security/tpm_nv/authorize.rs`). The key handle is flushed on every path, and the session on every failure.

`TPMA_NV_POLICY_DELETE` is refused on an owner index with `TPM_RC_ATTRIBUTES` (`an_owner_counter_cannot_carry_policy_delete`), so deletion is closed by the owner hierarchy and lockout authorisations instead (below).

## The release steps

These are release steps, done with the release key on the platforms the release ships for:

1. **Measure PCR 4, per boot path.** Boot the signed loader of the release on each supported platform family and read PCR 4 of the SHA-256 bank (`tpm2_pcrread sha256:4`), or take it from the loader `floor PCR 4` line. PCR 4 follows the boot path as well as the loader: firmware that tries a boot option and fails before this one changes it. On QEMU with OVMF the same image measured `7a84…0bc6` booted alone and `40bc…9385` with a blank NVMe disk whose boot option OVMF tried first. So the release measures, for each platform family, the stick path and the installed-disk path, and signs an approval for each value. On the installed disk two PCR 4 values occur, measured under QEMU with OVMF. The first boot after the install starts through the generic entry of the firmware for the disk, before the loader has placed its own, and measured `36b2…685d`, the value of the stick for the same image. Every later boot starts through the `NØNOS` entry, whose device path names the partition and the file, and measured `2f0b…73d3` on each of them. The value to measure and sign for the installed path is the one from a boot through the `NØNOS` entry, the second boot after an install or any later one; the first boot is covered by the approval of the stick. The loader compiles in the kernel attestation root (`NONOS_KERNEL_ATTEST_ROOT`, `nonos-bootloader/build.rs`), so every release loader measures differently and its approvals are signed afresh; `floor.approval` carries the whole set (at most 32 entries), and the loader uses the entry that matches the PCR 4 it finds. PCR 4 stays the binding: it is measured by the firmware, so it shows that the enrolled loader ran, while a PCR the loader extends itself starts at zero on every reset and another system can replay the same extends.
2. **Sign the approvals.** `nonos-policy-approve floor --key <release key> --pcr4 <hex> [--pcr4 <hex> ...] --out floor.approval` (`tools/nonos_policy/floor.py`, `tools/nonos_policy/cli.py`). The file is `NONOSFA1`, then 100-byte entries: the command code (u32, big-endian), the approved digest, and the signature r and s. At most 32 entries.
3. **Ship it** beside the loader as `\EFI\nonos\floor.approval` (`nonos-bootloader/src/boot/crypto/rollback/policy.rs`). The loader hands the file to the kernel as a module of kind 10, and the installers copy it to the disk they write, as they copy `kernel.approval` (`nonos-bootloader/src/entry/floor_approval.rs`, `MkInstallSource` kind 10, `userland/nonos_disk/src/image/nonos.rs`).
4. **The gate.** Every family the release supports is declared in `nonos-data/trust/policy/floor_paths.toml`, each with its stick path and its installed path and the PCR 4 measured on each. The seal places the staged `floor.approval` (`APPROVAL`, [`tools/nonos_seal/floor_gate.py:29`](../../tools/nonos_seal/floor_gate.py#L29 "APPROVAL")) in the ESP and, for a release profile, refuses to write the USB image and the ISO until the file is fit (`tools/nonos_seal/floor_gate.py`): it starts `NONOSFA1`, every entry is a floor command whose signature verifies against the release policy key the loader pins (`nonos-data/trust/policy/device_policy_p256.pub`), so a file signed by a development scratch key is refused, and every declared path has an entry for each of the three commands at its PCR 4. A declaration with no path is refused. The ESP stays in place after a refusal, so its loader can be booted on each family to read PCR 4. The publication step runs the same check on the image it ships, `tools/nonos-release-floor-check --image <nonos.img>` (or `--esp <dir>`; one function, `tools/nonos_policy/floor_check.py`). Development profiles are not gated. Tests: `tools/nonos_release_tests/test_floor_gate.py`.

A boot path no approval covers fails safe. The loader says so in one warning, `floor approvals: none for PCR 4 <hex>; the floor is held, not raised` (`Approvals::cover`, `nonos-bootloader/src/boot/crypto/rollback/policy.rs`). The floor is read and holds, nothing increments it, and the kernel still keeps the accepted index in the floor shadow. The next boot on an approved path raises the TPM floor to that index (`an_unapproved_boot_path_holds_the_floor_and_an_approved_one_raises_it_to_the_shadow`).

This holds on every profile, Hardened and Air-Gapped included (`raise_rule`, `nonos-bootloader/src/security/anti_rollback/raise_rule.rs`, called from `boot/crypto/rollback/raise.rs`). On those two profiles a raise the TPM refused although an approval covers this PCR 4 still stops the boot: the approval was valid, so the refusal points to a pair someone defined first under another policy, or to a TPM that does not work. Other profiles show a warning and boot. Without a readable floor at all, the floor rule decides as before (`floor_rule.rs`).

On an installed disk the loader keeps the boot path to one PCR 4 itself (`nonos-bootloader/src/boot_entry/`). The first time it boots from a fixed disk (no USB node on its path, block I/O media not removable) and finds no Boot#### option whose device path is its own, in full or in the short form from the hard drive node on, it creates one named `NØNOS`, puts it first in BootOrder and records the number of the option with the SHA-256 of its own device path in `NonosBootEntry`, a non-volatile, boot-service-only variable under the NØNOS vendor GUID `ea3b3eff-4fef-4681-b175b` (`record.rs`). It logs `boot entry Boot#### NØNOS created and placed first` that once. If an option for it exists already, it records that and changes nothing. Once the record exists for its path it writes no option and no order again: a person who moves another system first, or removes the entry, keeps that choice. The record answers for that path alone, so NØNOS installed to another disk of the same machine places its own entry once. Any image booted from a fixed disk counts, a live image written to an internal disk included. `nonos-qemu --stick` attaches the image as a SATA disk, which is fixed, so a stick boot there places an entry; a USB stick on real hardware has a USB node on its path and places none. It never reads or changes another system options beyond comparing their device paths.

The tests do the same with a test release key and the PCR 4 of the swtpm, through the same tool (`userland/tpm_enroll_proofs/src/security/tpm/live/floor_release.rs`). The image build stages no `floor.approval` yet (see the end of this page).

## Squatting and the name check

Before NØNOS holds the owner authorisation anyone can define either index first. The loader reads the public area of each index with `TPM2_NV_ReadPublic`, checks that the name the TPM answers is the hash of that area, and compares the area with its own definition, WRITTEN and WRITELOCKED masked (`nonos-bootloader/src/security/tpm_nv/name_check.rs`). Equal areas mean equal names.

- Another definition is refused, and no floor is read from it.
- The definition of the loader with WRITTEN clear is adopted: it holds nothing, and only the approved policy writes it.
- The definition of the loader with WRITTEN set holds a value only the approved policy could write.

The kernel makes the same check on the answer of the TPM before it reports the pair as the loader (`src/security/tpm/owner/pair_names.rs`, `state.rs`).

## Migration from the old pair

When the protected base is first written, the floor of the old pair is carried over (`base` in `nonos-bootloader/src/security/tpm_nv/floor_seq.rs`, `old_floor` in `old_pair.rs`). The loader reads the old counter and base with the empty password, read-only. It raises the new counter, under the policy, until it is at least the old floor, writes the new base as the new counter less the old floor, and write-locks it. The new floor then equals the old one. An interrupted migration leaves the base unwritten, and the next boot repeats it from the old pair, so the floor never comes back lower than the old one. The old pair is left in place; deleting it is a later step. The kernel reads the new pair in the same release (`src/security/tpm/boot_reads/floor.rs`).

## The floor shadow (step 2)

A TPM clear deletes both indices, and the platform hierarchy can clear a TPM without the authorisation of the owner; a firmware menu offers that to whoever sits at the machine. So the data volume keeps a floor shadow: the highest rollback index this installation accepted, in plain text in bytes 116..128 of the key header sector, `SHDW` then the index, both little-endian (`src/fs/blockfs_volume/shadow_field.rs`; `nonos-bootloader/src/loader/file/floor_shadow.rs`).

- The loader hands the index it accepted to the kernel in a handoff module record of kind 9 (`nonos-bootloader/src/handoff/types/rollback.rs`, `src/boot/handoff/types/rollback.rs`).
- After the data volume opens, the kernel raises the shadow to that index and never lowers it (`record` in `src/fs/blockfs_volume/floor_shadow.rs`, called from `open_machine.rs`).
- At the next boot the loader reads the shadow from its own disks and holds the image to `max(TPM floor, shadow)` (`floor_rule` in `nonos-bootloader/src/security/anti_rollback/floor_rule.rs`, `nonos-bootloader/src/boot/crypto/rollback/floor.rs`). After a clear the protected pair starts again at 0, the shadow keeps an older kernel out, and the first accepted boot raises the new pair back to the index of the image.
- Without a readable TPM floor, a profile that requires a TPM still refuses to boot. Any other profile is held to the shadow alone and says so on the panel.

The shadow is unauthenticated. It lies outside the sealed key and its associated data, so writing it opens nothing. Whoever can write the disk can lower or erase it. Against a party who both clears the TPM and edits the disk it holds nothing, and the platform offers no store that would.

## A deleted base

Before the installer seals the owner hierarchy, the empty owner password deletes the base of the pair with `TPM2_NV_UndefineSpace`. The loader defines the base before the counter is first incremented, so a counter that has been written always has its base beside it. A written counter with no base reads as deleted (`base_start` in `nonos-bootloader/src/security/tpm_nv/pair_read.rs`), and the loader refuses to boot a profile that signs its kernel, saying that the rollback record of the TPM was deleted and that a TPM clear in the firmware setup starts it again (`deleted_base` in `nonos-bootloader/src/boot/crypto/rollback/floor.rs`). A profile that does not sign its kernel boots and warns. A clear deletes both indices, the next boot starts the pair as on a new TPM, and the floor shadow holds older kernels out meanwhile. A machine whose base define failed after its counter was written, under a loader that wrote the counter first, reads the same way and takes the same clear. Tests against swtpm: `userland/tpm_enroll_proofs/src/security/tpm/live/floor_base_deleted_tests.rs`.

## Owner and lockout authorisations

With the pair under policy, only the empty owner and lockout authorisations remain open: with them a party can `TPM2_NV_UndefineSpace` the pair or run `TPM2_Clear` through the lockout hierarchy, and the floor starts again at 0. The interim system call `MkTpmOwner` (`MTOW`, `src/syscall/microkernel/tpm_owner.rs`) closes both. It is removed once the TPM service exists (step 3).

**STATE**, any valid token: bit 0 ownerAuthSet, bit 1 lockoutAuthSet (TPMA_PERMANENT through `TPM2_GetCapability`), bit 2 the protected pair exists and passes the name check (`src/security/tpm/owner/state.rs`).

**SEAL**, refused in this order, each with its own errno:

1. The caller is system tier and is one of the disk installers of the kernel: the pid the kernel recorded when it spawned the window installer (`capsule_install`) or the command-line one (`install-cli`) from its embedded image, still alive, whose measurement in the attestation registry is the kernel BLAKE3 of that image (`src/userspace/capsule_install/identity.rs`). EACCES.
2. The boot is a live boot (`blockfs_volume::live`, `src/fs/blockfs_volume/live.rs` and `live_rule.rs`). The plan of the disk the block layer chose is read, and each outcome has one answer: a plan gives `Plan::is_live`, true when its volume is empty; a sector without a plan gives true; a disk no kernel driver brought up, on a boot whose loader read the store, gives true; any other error, a disk not ready among them, decides nothing and the plan is read again at the next ask. An install boot never opens the machine volume, so the first caller reads the plan, and the volume open decides by the same rule. The first definite answer stands for the rest of the boot. The kernel writes only the key header (sector 1 of the plan partition, `key_header_io.rs`) and never the plan sector, and the installer writes the disk it installs to; the latch keeps a plan sector that something with raw access to the boot disk rewrites later from changing the answer. This is one of the six gates: a disk forged to read as live still needs the attested identity of the installer, both hierarchies unsealed, the pair name check and the consent of the person. EPERM.
3. Neither authorisation is set. EALREADY; nothing is sent.
4. The pair exists and is that of the loader, on the answer of the TPM. ENOENT.
5. The call carries the consent flag, which the installers pass only after the person said yes. EINVAL.
6. The TPM implements `TPM2_SetPrimaryPolicy` (TPM_CAP_COMMANDS). ENOTSUP.

Then, each step only after the last succeeded, none retried (`src/security/tpm/owner/seal.rs`):

1. `TPM2_SetPrimaryPolicy(owner)` to `PolicyCommandCode(TPM2_CreatePrimary)`. Every key the kernel derives (the volume keys, the device secret, the local build identity) comes from `TPM2_CreatePrimary` under the owner hierarchy. Once the authValue of the owner is set, the kernel creates that primary through a policy session that reaches this digest (`src/security/tpm/machine_key/primary.rs`). The seed and templates are unchanged, so every key keeps its value, and no other owner command is opened.
2. A probe key derived through the empty password and again through that policy. The two must be the same bytes, or SEAL stops with the TPM still unsealed.
3. The authValue of the owner, those of then the lockout: each 32 bytes from the RNG of the kernel, sent once and wiped. Nobody holds them afterwards.

A stop returns EIO and writes the steps done to the word of the caller. The kernel logs `tpm: owner and lockout sealed by <installer measurement prefix>` on success. The new authValue crosses the bus of the TPM in the clear during SEAL, as TPM 2.0 allows with an unsalted session.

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
| NV_Increment, NV_Write, NV_WriteLock of the pair | loader `tpm_nv/pair_cmd.rs` | the policy of the release, unchanged |

**Who can reach the TPM.** NØNOS userland sends the TPM nothing itself: the kernel maps the register window of the TPM and builds every command (`src/security/tpm`), and every authorisation it sends is fixed, an empty password or a policy session with an empty HMAC, never a value a caller supplies. No system call makes the kernel create an object or index under the authValue of a caller. The register window of the TPM is also refused to every capsule: the ACPI region rule counts it among the hardware of the kernel (`Hardware::Tpm`, `src/hardware/broker/acpi/kernel/hardware.rs`), so neither an OperationRegion nor a platform device the ACPI capsule describes can reach it, and the MMIO grant path refuses it whatever device names it (`src/hardware/broker/mmio/forbidden_tpm.rs`). NKA-2026-006 found both paths admitting it.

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

## Tests

Against swtpm, with the code of the loader and the kernel (`userland/tpm_enroll_proofs/src/security/tpm/live/`):

- `floor_tests.rs`, step 1:
  - a new TPM starts at 0 and the policy raises the floor to 5, with the base write-locked and the kernel reading 5;
  - an increment or base write from another PCR 4 is refused;
  - a fresh pair on a TPM whose PCR 4 has no approval stays unwritten;
  - an index squatted under another name is refused, and one with the name of the loader is adopted;
  - the old pair floor of 3 is carried across;
  - a TPM whose counters counted still starts the floor at 0 after a clear;
  - an owner counter cannot carry POLICY_DELETE.
- `floor_authorisation_tests.rs`, step 1:
  - increments and base writes without the policy are refused, by the authValue of the index and by owner authorisation;
  - after the owner and lockout are sealed, undefine and the lockout clear fail.
- `floor_shadow_tests.rs`, step 2: raise to 5, the kernel records 5, the TPM is cleared, index 4 is refused, index 5 boots, and the floor reads 5 again.
- `owner_state_tests.rs`: STATE on a new TPM, the owner and lockout bits, and the name check of the kernel against the pair of the loader, which also checks that the definition of the kernel is the loader byte for byte.
- `seal_tests.rs`, SEAL:
  - each refusal leaves the TPM as it was;
  - probes that differ stop SEAL with both authorisations clear;
  - after SEAL way 1 key and way the wrapping key of 3 are the same bytes as before;
  - undefine (`0x9A2`), the lockout clear (`0x98E`) and a password CreatePrimary (`0x9A2`) fail;
  - the floor holds and the release policy still raises it.
- `da_lockout_tests.rs`: what a lockout stops, measured.
- `floor_release.rs`: the loader PCR 4 read is that of the TPM, and the release tool `--dev` file is the development form of the loader.

- `hardened_raise_tests.rs`: on Hardened, a PCR 4 no approval covers holds the floor and boots, and a raise the TPM refuses through a squatted counter while an approval covers this PCR 4 stops the boot.

On the host, `nonos-bootloader/boot_proofs` pins the pair definition, the name check, the approvals file, the shadow place and format, the rule for a floor that was not raised on every profile, and the boot entry of the loader: its load option, the one move in BootOrder and which option is its own (`floor_pair_tests.rs`, `floor_shadow_tests.rs`, `floor_rule_tests.rs`, `raise_rule_tests.rs`, `boot_entry_tests.rs`).

## Development images

A development image ships no approvals, so its floor is held to the shadow or is off, and its log says which. `make dev-floor-approve PCR4=<hex>` (or `LOG=<boot log>`) signs approvals for the PCR 4 a development boot logged (`floor PCR 4 <hex>`) with the scratch device policy key of the development copy and puts them on the ESP of that image (`tools/nonos-dev-floor-approve`). It refuses an image nonos-dev-image did not build, a profile whose configuration is a release, and any key other than the scratch key the build of the copy pinned. Its file starts `NONOSFD1` in place of `NONOSFA1`, and the loader logs `floor approvals: dev scratch key`.

## Open

- **EK certificate behind OWNERREAD alone.** An EK certificate index without AUTHREAD is read with the authorisation of the owner (`src/security/tpm/enroll/nv_public.rs`), which fails after SEAL. Certificate indices normally carry AUTHREAD; on a TPM whose index does not, enrolment cannot read the certificate after SEAL. Accepted as a residual.
- **Approvals in a release image.** No release has declared its paths or staged `floor.approval` yet, so the gate refuses release media today (`floor_paths.toml` declares none). On a platform family a release does not declare, a new TPM gets no floor: Hardened and Air-Gapped refuse to boot there, and the other profiles boot held to the shadow or with the protection shown off.
