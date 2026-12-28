# Rollback floor authorisation: the protected pair and the release steps

This page covers the protected pair of TPM indices, the release steps, the name check against squatting, the migration from the old pair, the floor shadow and a deleted base.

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

(`auth_policy` in `nonos-bootloader/src/security/tpm_nv/policy_digest.rs`). The release key is the device policy key, P-256, compiled into the loader from `NONOS_DEVICE_POLICY_PUBKEY` (`nonos-bootloader/build.rs`, `stage_device_policy_key`; `nonos-bootloader/src/security/tpm_nv/policy_key.rs`). A write succeeds only in a policy session that reaches a digest the release key signed. The release signs one approved policy per command and per PCR 4 value:

```
approved = H( H(0^32 || TPM_CC_PolicyCommandCode || cc) || TPM_CC_PolicyPCR || sel(PCR 4) || H(PCR 4) )
signed   = ECDSA-P256( H(approved || FLOOR_REF) )
cc       in { NV_Increment, NV_Write, NV_WriteLock }
```

PCR 4 is the boot manager the firmware ran, which is this loader as the release enrolled it. Another operating system, or another loader, runs with another PCR 4 and cannot satisfy any approval. A loader update changes PCR 4, and the release ships approvals for the new value with it; the indices stay as they are.

For each write the loader starts a policy session, runs PolicyCommandCode and PolicyPCR, reads the digest with PolicyGetDigest, finds the release signature for that digest, loads the release key with LoadExternal, checks the signature with VerifySignature, and runs PolicyAuthorize with the ticket (`authorized` in `nonos-bootloader/src/security/tpm_nv/authorize.rs`). The key handle is flushed on every path, and the session on every failure.

`TPMA_NV_POLICY_DELETE` is refused on an owner index with `TPM_RC_ATTRIBUTES` (`an_owner_counter_cannot_carry_policy_delete`), so deletion is closed by the owner hierarchy and lockout authorisations instead (below).

## The release steps

These are release steps, done with the release key on the platforms the release ships for:

1. **Measure PCR 4, per boot path.** Boot the release signed loader on each supported platform family and read PCR 4 of the SHA-256 bank (`tpm2_pcrread sha256:4`), or take it from the loader `floor PCR 4` line, which a loader with no `floor.approval` beside it logs (`pcr4_note`, `nonos-bootloader/src/security/tpm_nv/pcr4_note.rs`). PCR 4 follows the boot path as well as the loader: firmware that tries a boot option and fails before this one changes it. On QEMU with OVMF the same image measured `7a84…0bc6` booted alone and `40bc…9385` with a blank NVMe disk whose boot option OVMF tried first. So the release measures, for each platform family, the stick path and the installed-disk path, and signs an approval for each value. On the installed disk two PCR 4 values occur, measured under QEMU with OVMF. The first boot after the install starts through the firmware generic entry for the disk, before the loader has placed its own, and measured `36b2…685d`, the stick value for the same image. Every later boot starts through the `NØNOS` entry, whose device path names the partition and the file, and measured `2f0b…73d3` on each of them. The value to measure and sign for the installed path is the one from a boot through the `NØNOS` entry, the second boot after an install or any later one; the first boot is covered by the stick approval. The loader compiles in the kernel attestation root (`NONOS_KERNEL_ATTEST_ROOT`, `nonos-bootloader/build.rs`), so every release loader measures differently and its approvals are signed afresh; `floor.approval` carries the whole set (at most 32 entries), and the loader uses the entry that matches the PCR 4 it finds. PCR 4 stays the binding: it is measured by the firmware, so it shows that the enrolled loader ran, while a PCR the loader extends itself starts at zero on every reset and another system can replay the same extends.
2. **Sign the approvals.** `nonos-policy-approve floor --key <release key> --pcr4 <hex> [--pcr4 <hex> ...] --out floor.approval` (`tools/nonos_policy/floor.py`, `tools/nonos_policy/cli.py`). The file is `NONOSFA1`, then 100-byte entries: the command code (u32, big-endian), the approved digest, and the r of the signature and s. At most 32 entries.

   With `--start` the file also holds three entries that name no PCR 4 (`nonos-bootloader/src/security/tpm_nv/start.rs`): NV_Increment and NV_Write with PolicyNvWritten(NO), and NV_WriteLock with PolicyNvWritten(YES). They start a floor on a machine whose PCR 4 is not listed, Hardened and Air-Gapped included. While the two indices stand, the TPM refuses a second increment or write, so they raise, lower and restart nothing: on such a machine the TPM floor stays at 0 and the floor shadow does the work. Another system can use them first, and then the floor is higher or the pair reads as broken, and never lower. Before the owner is sealed, the empty owner password deletes the indices, and then a start begins at 0 again as on a new TPM; what stands against that is the shadow, and the seal. A signature cannot be withdrawn without a new release key.
3. **Ship it** beside the loader as `\EFI\nonos\floor.approval` (`nonos-bootloader/src/boot/crypto/rollback/policy.rs`). The loader hands the file to the kernel as a module of kind 10, and the installers copy it to the disk they write, as they copy `kernel.approval` (`nonos-bootloader/src/entry/floor_approval.rs`, `MkInstallSource` kind 10, `userland/nonos_disk/src/image/nonos.rs`).
4. **The gate.** Every family the release supports is declared in `nonos-data/trust/policy/floor_paths.toml`, each with its stick path and its installed path and the PCR 4 measured on each. The seal places the staged `floor.approval` (`APPROVAL`, [`tools/nonos_seal/floor_gate.py:29`](../../tools/nonos_seal/floor_gate.py#L29 "APPROVAL")) in the ESP and, for a release profile, refuses to write the USB image and the ISO until the file is fit (`tools/nonos_seal/floor_gate.py`): it starts `NONOSFA1`, every entry is a floor command whose signature verifies against the release policy key the loader pins (`nonos-data/trust/policy/device_policy_p256.pub`), so a file signed by a development scratch key is refused, every entry is for a declared path or is one of the three of `--start`, and every declared path has an entry for each of the three commands at its PCR 4. A declaration with no path is refused. The ESP stays in place after a refusal, so its loader can be booted on each family to read PCR 4. The publication step runs the same check on the image it ships, `tools/nonos-release-floor-check --image <nonos.img>` (or `--esp <dir>`; one function, `tools/nonos_policy/floor_check.py`). Development profiles are not gated. Tests: `tools/nonos_release_tests/test_floor_gate.py`.

A boot path no approval covers fails safe. The loader says so in one warning, `floor approvals: none for this boot path; the floor is held, not raised`, without the value, since PCR 4 names the loader and the boot path of the machine (`Approvals::cover`, `nonos-bootloader/src/boot/crypto/rollback/policy.rs`). The floor is read and holds, nothing increments it, and the kernel still keeps the accepted index in the floor shadow. The next boot on an approved path raises the TPM floor to that index (`an_unapproved_boot_path_holds_the_floor_and_an_approved_one_raises_it_to_the_shadow`).

This holds on every profile, Hardened and Air-Gapped included (`raise_rule`, `nonos-bootloader/src/security/anti_rollback/raise_rule.rs`, called from `boot/crypto/rollback/raise.rs`). On those two profiles a raise the TPM refused although an approval covers this PCR 4 still stops the boot: the approval was valid, so the refusal points to a pair someone defined first under another policy, or to a TPM that does not work. Other profiles show a warning and boot. Without a readable floor at all, the floor rule decides as before (`floor_rule.rs`).

On an installed disk the loader keeps the boot path to one PCR 4 itself (`nonos-bootloader/src/boot_entry/`). The first time it boots from a fixed disk (no USB node on its path, block I/O media not removable) and finds no Boot#### option whose device path is its own, in full or in the short form from the hard drive node on, it creates one named `NØNOS` and reads it back, puts it first in BootOrder and reads that back, and only then records the number of the option with the SHA-256 of its own device path in `NonosBootEntry`, a non-volatile, boot-service-only variable under the NØNOS vendor GUID `ea3b3eff-4fef-4681-b175b` (`record.rs`). It logs `boot entry Boot#### NØNOS created and placed first` that once. If an option for it exists already, it records that and changes nothing, unless the option is the loader's own and BootOrder does not name it, as a reset between the two writes leaves it: that one is put first, read back, then recorded. No step removes an option or a variable of the firmware. Once the record exists for its path it writes no option and no order again: a person who moves another system first, or removes the entry, keeps that choice. The record answers for that path alone, so NØNOS installed to another disk of the same machine places its own entry once. Any image booted from a fixed disk counts, a live image written to an internal disk included. `nonos-qemu --stick` attaches the image as a SATA disk, which is fixed, so a stick boot there places an entry; a USB stick on real hardware has a USB node on its path and places none. It never reads or changes another system options beyond comparing their device paths.

The tests do the same with a test release key and the PCR 4 of the swtpm, through the same tool (`userland/tpm_enroll_proofs/src/security/tpm/live/floor_release.rs`). The image build stages no `floor.approval` yet (see the end of this page).

## Squatting and the name check

Before NØNOS holds the owner authorisation anyone can define either index first. The loader reads the public area of each index with `TPM2_NV_ReadPublic`, checks that the name the TPM answers is the hash of that area, and compares the area with its own definition, WRITTEN and WRITELOCKED masked (`nonos-bootloader/src/security/tpm_nv/name_check.rs`). Equal areas mean equal names.

- Another definition, of another system or of a loader with another release key, is refused, no floor is read from it, and the boot stops on every signed profile but Recovery. One the firmware itself made (PLATFORMCREATE), which no running system can make and a TPM clear leaves, counts as a floor never started.
- The definition of the loader itself with WRITTEN clear is adopted: it holds nothing, and only the approved policy writes it.
- The definition of the loader itself with WRITTEN set holds a value only the approved policy could write.

The kernel makes the same check on the answer of the TPM before it reports the pair as the loader (`src/security/tpm/owner/pair_names.rs`, `state.rs`).

## Migration from the old pair

When the protected base is first written, the floor of the old pair is carried over (`base` in `nonos-bootloader/src/security/tpm_nv/floor_seq.rs`, `old_floor` in `old_pair.rs`). The loader reads the old counter and base with the empty password, read-only. It raises the new counter, under the policy, until it is at least the old floor, writes the new base as the new counter less the old floor, and write-locks it. The new floor then equals the old one. An interrupted migration leaves the base unwritten, and the next boot repeats it from the old pair, so the floor never comes back lower than the old one. The old pair is left in place; deleting it is a later step. The kernel reads the new pair in the same release (`src/security/tpm/boot_reads/floor.rs`).

## The floor shadow (step 2)

A TPM clear deletes both indices, and the platform hierarchy can clear a TPM without the authorisation of the owner; a firmware menu offers that to whoever sits at the machine. So the data volume keeps a floor shadow: the highest rollback index this installation accepted, in plain text in bytes 116..128 of the key header sector, `SHDW` then the index, both little-endian (`src/fs/blockfs_volume/shadow_field.rs`; `nonos-bootloader/src/loader/file/floor_shadow.rs`).

- The loader hands the index it accepted to the kernel in a handoff module record of kind 9 (`nonos-bootloader/src/handoff/types/rollback.rs`, `src/boot/handoff/types/rollback.rs`), with the floor it held the index against, whether the TPM, the shadow alone or nothing kept that floor, the signatures that passed, and whether they passed under the release keys the repository publishes or under other ones (`nonos-bootloader/build_trust/key_class.rs`).
- After the data volume opens, the kernel raises the shadow to that index and never lowers it (`record` in `src/fs/blockfs_volume/floor_shadow.rs`, called from `open_machine.rs`).
- At the next boot the loader reads the shadow from its own disks and holds the image to `max(TPM floor, shadow)` (`floor_rule` in `nonos-bootloader/src/security/anti_rollback/floor_rule.rs`, `nonos-bootloader/src/boot/crypto/rollback/floor.rs`). After a clear the protected pair starts again at 0, the shadow keeps an older kernel out, and the first accepted boot raises the new pair back to the lower of the image index and the shadow (`raise_target`).
- Without a readable TPM floor, a profile that requires a TPM still refuses to boot. Any other profile is held to the shadow alone and says so on the panel.

The shadow is unauthenticated. It lies outside the sealed key and its associated data, so writing it opens nothing. Whoever can write the disk can lower or erase it. Against a party who both clears the TPM and edits the disk it holds nothing, and the platform offers no store that would.

## A deleted base

Before the installer seals the owner hierarchy, the empty owner password deletes either index of the pair with `TPM2_NV_UndefineSpace`. The loader defines the base before the counter is first incremented, so a counter that has been written always has its base beside it. A written counter with no base reads as deleted (`base_start` in `nonos-bootloader/src/security/tpm_nv/pair_read.rs`), and the loader refuses to boot a profile that signs its kernel, saying that the rollback record of the TPM was deleted and that a TPM clear in the firmware setup starts it again (`stopped` in `nonos-bootloader/src/boot/crypto/rollback/floor.rs`). A profile that does not sign its kernel boots and warns. A clear deletes both indices, the next boot starts the pair as on a new TPM, and the floor shadow holds older kernels out meanwhile. A base deleted and defined again empty looks like a start that lost power between the increment and the base write; when the shadow is above 0 a floor ran here, and the loader reads it as deleted. A machine without a shadow cannot tell, and its floor starts again at 0. The other half counts too: a written base beside a counter that is gone, or not written, reads as broken and nothing is started, since the TPM would start the new counter above every value it held and the floor would stand above every release. After a clear on a machine with a shadow, a power cut in the instant between the first increment and the base write asks for one more clear. A machine whose base define failed after its counter was written, under a loader that wrote the counter first, reads the same way and takes the same clear. Tests against swtpm: `userland/tpm_enroll_proofs/src/security/tpm/live/floor_base_deleted_tests.rs` and `floor_apart_tests.rs`.
