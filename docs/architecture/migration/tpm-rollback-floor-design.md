# TPM and rollback floor: target design

How the floor is kept, what the TPM service does, and the one command that stays in ring 0.

## Target design

### The floor

What the TPM allows decides the design. An index the owner hierarchy defines cannot carry `TPMA_NV_POLICY_DELETE`: the TPM 2.0 library specification (Part 2, `TPMA_NV`; Part 3, `TPM2_NV_DefineSpace`) refuses `POLICY_DELETE` unless `PLATFORMCREATE` is also set, and `PLATFORMCREATE` needs the platform hierarchy, which PC firmware normally disables before it starts the loader. The repository already shows this: the swtpm test `an_owner_counter_cannot_carry_policy_delete` defines the counter with the command of the loader itself and `POLICY_DELETE` added, and the TPM answers `0x2C2`, `TPM_RC_ATTRIBUTES` on `publicInfo` ([`userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs:182-183`](../../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs#L182-L183 "publicInfo")); the loader header says the same ([`nonos-bootloader/src/security/tpm_nv/pair.rs:57`](../../../nonos-bootloader/src/security/tpm_nv/pair.rs#L57 "TPM_RH_OWNER")). The loader defines both indices under `TPM_RH_OWNER` (the `authHandle` in [`nonos-bootloader/src/security/tpm_nv/consts.rs:22-26`](../../../nonos-bootloader/src/security/tpm_nv/consts.rs#L22-L26 "DEFINE_COUNTER_CMD")).

So an owner index is deleted with `TPM2_NV_UndefineSpace` under the owner authorisation and by nothing narrower, and the whole owner hierarchy, both indices with it, is deleted by `TPM2_Clear` under the lockout or the platform authorisation. The design protects each path where the TPM allows it and records the floor outside the TPM for the path it cannot close.

- **Deletion is stopped by ownerAuth and lockoutAuth.** After the loader has defined the indices on the first boot, the installer, through the tpm service, sets ownerAuth and lockoutAuth (`TPM2_HierarchyChangeAuth`) to random values and keeps neither. Then no software on the machine can undefine either index or clear the owner hierarchy; only the clear remains of the firmware. Keeping neither value means NØNOS cannot redefine the indices later either; a later change of the indices goes through a TPM clear, which the floor shadow below guards.
- **Increment is bound to the genuine loader.** The counter is defined with `TPMA_NV_POLICYWRITE` and an `authPolicy` of `PolicyAuthorize(release_policy_key)`. The release key signs an approved policy of `PolicyCommandCode(TPM2_CC_NV_Increment)` and `PolicyPCR` over PCR 4 as it stands when the enrolled loader runs. A signed approval without the PCR term would be public and replayable, so it would stop nobody; the PCR term is what confines increments to the loader. PCR 4 differs between firmware boot paths, because firmware also measures a failed attempt at another boot option, so the release signs one approval per platform family and per boot path (the live stick and the installed disk), and the installer puts the NØNOS entry first in `BootOrder` so the installed path stays fixed ([15-decisions.md](../15-decisions.md), question 6). Increments only raise the floor, so what this guards against is denial of boot, a lesser harm than rollback.
- **The base is written only under the same policy.** It stays written once and write-locked until deleted, as today ([`nonos-bootloader/src/security/tpm_nv/pair.rs:62-71`](../../../nonos-bootloader/src/security/tpm_nv/pair.rs#L62-L71 "POLICYWRITE")), but its write moves from `AUTHWRITE` with an empty password to `TPMA_NV_POLICYWRITE` with the counter `authPolicy`; the approved policies of the release key cover `TPM2_NV_Write` and `TPM2_NV_WriteLock` under the same PCR 4 term. An index `authValue` is chosen by whoever defines it and is not part of its name, so with `AUTHWRITE` a squatter that defined a correctly named base would know the password and could have written it. With `POLICYWRITE` the `authValue` opens no write.
- **Reads stay authorised by the index with an empty password** (`TPMA_NV_AUTHREAD`, empty `authValue`), so the floor can be read by anyone, which leaks nothing, and the read path of [`src/security/tpm/boot_reads/floor.rs:44-62`](../../../src/security/tpm/boot_reads/floor.rs#L44-L62 "read") keeps working unchanged.

#### Squatted indices

Before NØNOS is installed, the owner authorisation is empty, so anyone can define `0x01000022` or `0x01000023` first. The loader therefore never trusts an index it finds: it reads the public area of each index with `TPM2_NV_ReadPublic` and compares the name of the index with the name of its own definition. The name is `nameAlg` followed by the hash of the public area, which holds the index handle, `nameAlg`, the attributes, `authPolicy` and `dataSize`; the TPM returns the public area and its name together, and the loader checks both.

- **A different name is refused.** The floor is then unreadable, and the rule of the today applies: refuse under a profile that requires a TPM, boot with protection off otherwise. The installer reports it.
- **An equal name with `TPMA_NV_WRITTEN` clear is adopted.** The index is exactly the definition of the loader itself and holds nothing yet, so the loader writes it as on a fresh TPM.
- **`TPMA_NV_WRITTEN` set means the write policy was satisfied.** For both indices that policy is the loader-bound one above, so a squatter cannot have written either. For the counter, written means incremented under it.
- **The state bits are part of the name.** `TPMA_NV_WRITTEN` and, for the base, `TPMA_NV_WRITELOCKED` change the attributes and with them the name. The loader compares the public area with those state bits masked, or equivalently holds the expected name for each allowed state (unwritten; written; written and locked).
- **What a squatter keeps.** It can still undefine the index, which is the deletion case again, closed by the owner authorisation. It chose the `authValue`; with `POLICYWRITE` that opens no write, and with `AUTHREAD` a non-empty value only makes the loader read fail. That is a refusal to boot or an unprotected boot, never a rollback.

#### When the owner authorisation is already taken

Windows sets the owner authorisation to a random value and does not keep it. On a machine where another system has done that before NØNOS is installed, the loader `TPM2_NV_DefineSpace` under an empty owner authorisation fails, no index exists, and the floor read returns nothing. The loader today then refuses to boot under a profile that requires a TPM and otherwise boots with "rollback protection is off" ([`nonos-bootloader/src/security/anti_rollback/floor_rule.rs:58-64`](../../../nonos-bootloader/src/security/anti_rollback/floor_rule.rs#L58-L64 "floor_rule"), [`nonos-bootloader/src/boot/crypto/rollback/floor.rs:32-58`](../../../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L32-L58 "enforce_floor")). The target keeps that rule, with two additions:

- The installer reads `ownerAuthSet` from `TPM_PT_PERMANENT` before installing and says, before anything is written, that the TPM floor is unavailable unless the TPM is cleared, and that a clear ends the other system TPM-bound keys (for Windows, BitLocker TPM protector).
- The floor shadow below still holds, so such a machine has rollback protection against anyone who cannot write its disk.

The reverse order has the same shape: once NØNOS holds the owner authorisation, another system that wants it asks for a TPM clear, and the clear deletes both indices.

#### The delete-both reset

Undefining both indices, or a TPM clear (`TPM2_Clear` under the lockout authorisation, or the clear of the firmware itself under the platform authorisation, which no operating system can prevent), leaves no counter and no base. On the next boot the loader defines a counter, which the TPM starts above every value a counter on it has held, writes the base equal to it and reads floor 0 (`base` in `nonos-bootloader/src/security/tpm_nv/floor_seq.rs`). The TPM state then matches a machine never installed, and the swtpm test `a_tpm_whose_counters_counted_starts_the_floor_at_zero_through_a_clear` pins that behaviour on purpose ([`userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs:151-174`](../../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs#L151-L174 "a_tpm_whose_counters_counted_starts_the_floor_at_zero_through_a_clear")). Deleting only the base has the same effect. With the authorisations set, only the firmware clear remains, and an A3 attacker with physical access can use it.

#### The floor shadow

An "enrolled" marker in the header of the encrypted data volume has been proposed (`docs/security/rollback-floor-authorisation.md`), so that an installed machine whose floor has restarted at 0 is caught. This specification keeps the aim and changes three things.

1. **The loader must read it.** The rollback check happens before the kernel runs. A rolled-back kernel will not check a marker it predates, so a check in the kernel or the volume service comes too late. The loader has no data-volume code at `551bbd34` (its file code finds `kernel.bin` on its own volume, [`nonos-bootloader/src/loader/file/own_volume.rs:29-32`](../../../nonos-bootloader/src/loader/file/own_volume.rs#L29-L32 "own_volume")), so this adds a small, fixed-offset read through UEFI block I/O.
2. **It must be outside the encryption.** The loader holds no volume key, and after a TPM clear no key exists to derive one. The marker is a plaintext field of the header.
3. **It should carry a value.** A bit saying "enrolled" can only turn a reset into a refusal, and a legitimate clear (a firmware update, another system asking for ownership) then stops every boot until someone re-enrols. A **floor shadow**, the highest rollback index this installation has accepted, lets the loader hold `floor = max(TPM floor, shadow)`, boot the current kernel, whose index is at least the shadow, and raise the fresh TPM counter back to it with the current `raise_with`. A legitimate clear then heals itself on the next boot, and only an older kernel is refused. The volume service writes the shadow after a successful boot, from the index the loader passes in the handoff (a new field; the handoff carries no rollback index today). The loader only reads the shadow.

What it does not do: the shadow is unauthenticated, and no key survives a clear to authenticate it. An attacker who can write the disk can erase or lower it, and A3, which includes booting another system, can. So the shadow stops a reset by anyone who does not also edit the disk, and turns every accidental reset into a non-event; against an A3 attacker who both clears the TPM and edits the disk, nothing short of a measured, write-protected store would do, and the platform offers none to the OS. An attacker who raises the shadow refuses current kernels, which needs disk write and so adds nothing to wiping the disk. A reinstall formats the volume and starts a fresh shadow, which is the intended meaning of a reinstall.

The new counter index avoids redefining a live index whose attributes cannot be changed. Migration defines the new pair and sets the new base to the value of the new counter less the old floor, so the floor carries across.

### The TPM service

The `tpm` userland service holds the TPM locality-0 page as a device MemoryObject, received from devmgr, and the ACPI TPM2 table as a read-only MemoryObject from acpi (today the transport reads the start method from that table, `src/security/tpm/transport/detect.rs`). It serialises every command, as the kernel `transact` lock does today, and serves:

```rust
enum TpmRequest {
    PcrRead { pcrs: u32 },                          // bitmap of PCR indices
    PcrExtend { pcr: u8, digests: Bytes },          // PCRs other than 14; PCR 14 is the kernel
    FloorRead,                                      // -> { counter: u64, base: Option<u64> }
    MachineKey { label: Bytes },                    // the label is prefixed by the caller badge-derived namespace
    DeviceSecret { purpose: u32 },                  // only from callers whose badge is vendor-authority
    Enrol(EnrolStep),                               // ek_public, ek_certificate, ak_public, activate_credential, ak_sign
    Quote { pcrs: u32, nonce: [u8; 32] },           // only from attest
}
```

Who may ask what is decided by the badge on the endpoint capability of the caller, which init mints: attest gets `PcrExtend` and `Quote`, volume gets `MachineKey` under its own label space and `DeviceSecret`, verifier gets `MachineKey` under `local_build/`, and so on. Today the label is bound to the attested namespace of the caller inside the kernel (`src/syscall/dispatch/crypto/machine_key.rs`); the badge carries the same binding.

### What stays in ring 0

One command: `PCR_Extend` of PCR 14, issued by the kernel at `process_start` from its append-only measurement log, at locality 1, through a minimal FIFO or CRB command path of about 300 lines. Everything else in `src/security/tpm` leaves, and the kernel maps only the locality-1 register page. [09-target-spawn-and-boot-trust.md](../09-target-spawn-and-boot-trust.md), "PCR 14 and receipts", gives the reason: AgentProof receipts and the nsh attestation replay PCR 14, and a userland service that decided what reaches it could skip, reorder or invent capsule events. With the kernel extending, a compromised tpm service can only add extra extends, which break the replay and fail closed.

The kernel and the tpm service share the TPM through its locality arbitration, so neither waits on a lock the other holds. Whether the shipped platforms expose locality 1 to the OS is a platform check ([14-open-questions.md](../14-open-questions.md)).
