# TPM and rollback floor: migration steps and risks

The order of the move, whether the in-place fix still matters, and what can go wrong.

## Migration steps

1. **Protected indices in the bootloader and the installer.** Define the new pair as above and migrate the floor; the installer sets the owner and lockout authorisations after the first boot and reports an `ownerAuthSet` TPM before installing; correct the header comment in `floor_seq.rs` and the rollback documentation.
   *Invariant*: no software without ownerAuth or lockoutAuth can delete either index; no increment or base write succeeds outside the enrolled loader PCR 4 state; the loader uses an index only if its name equals the definition of the loader. *Test*: the audit `swtpm` rig as a host test beside `userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs`: undefine, clear under lockout, increment and base write from a different PCR 4 all fail; an index pre-defined with a different name (other attributes, `authPolicy` or size) is refused; an index pre-defined with the right name and `TPMA_NV_WRITTEN` clear is adopted and the floor starts as on a fresh TPM; `an_owner_counter_cannot_carry_policy_delete` keeps passing.
2. **The floor shadow.** The handoff field, the volume service write after a successful boot, and the loader read and `max` rule.
   *Invariant*: after any TPM reset on an installed machine, a kernel below the shadow is refused and the current kernel boots and restores the TPM floor. *Test*: under `swtpm`, raise the floor to 5, clear the TPM, offer index 4 (refused) and then index 5 (boots; the floor reads 5 again). The kernel read of the new pair (`src/security/tpm/boot_reads/floor.rs`, now `0x01000022` and `0x01000023`, still an empty-password index read) lands in the same step, and the floor of the verdict equals the log line of the loader.
3. **The tpm service.** Ship the userland service holding the locality-0 page, with the command builders of the today moved into a `no_std` crate. Move `MkDeviceSecret`, `MkEnroll`, `MkAttestDoc`, `CryptoMachineKey` and the volume and the key derivations of local build to it, one at a time; each kernel call stays until its last user moves.
   *Invariant*: every key derived is the same bytes as before (same label, same PCR policy). *Test*: derive each key both ways in a test build and compare; open an existing data volume.
4. **Boot verdict to userland, PCR 14 at locality 1.** The attest service computes the boot verdict through the tpm service; init gates the boot set on it. The kernel PCR 14 extend moves from the full driver to the minimal locality-1 command path, fed from the append-only measurement log.
   *Invariant*: the same PCR 14 value for the same boot set, in the same order. *Test*: quote PCR 14 before and after for a fixed boot set.
5. **Remove the rest of the kernel TPM code.** Delete `src/security/tpm` apart from the extend path, `src/security/boot`, `src/security/capsule_measure` and `src/security/attest_doc`; the kernel maps only the locality-1 page.
   *Invariant*: the only TPM command ring 0 sends is `PCR_Extend` of PCR 14. *Test*: a kernel build contains one TPM command code, `0x182`; boot, receipts and nsh attestation verify through the service.

## Does the in-place fix stay necessary?

Yes. It is the fix: the authorisations on the owner and lockout hierarchies, the write and increment policies, the name check and the shadow are what stop a local TPM user, wherever the code that reads the floor runs. Moving the read to userland neither helps nor hurts. The remediation of the audit itself, `POLICY_DELETE` on the base, cannot be applied to an owner index, as above.

## Risks

- **TPM sharing.** Two drivers for one TPM corrupt the command sequences of each other. The driver of the kernel must be gone, or idle and unmapped, before the service maps the window; step 5 follows step 3 with no overlap in which both send commands.
- **Machines already in the field.** Their indices were defined without policy. Step 1 leaves the old indices in place and stops trusting them; an attacker can still play with the old pair, which nothing reads.
- **Owner authorisation.** Discarding the owner and lockout values is deliberate: nothing in NØNOS needs them after the first boot. A user who later wants the TPM for another system clears it from the firmware, and the shadow restores the floor on the next NØNOS boot.
- **Dual boot.** A machine where another system holds the owner authorisation has no TPM floor; under a profile that requires one it does not boot, and otherwise it relies on the shadow. The installer says so before it writes anything.
- **The PCR term of the increment policy.** A firmware update changes PCR 4 and, until a release approves the new value, stops increments. The loader then cannot raise the floor; it still boots kernels at or above it, and the shadow keeps the accepted index.
