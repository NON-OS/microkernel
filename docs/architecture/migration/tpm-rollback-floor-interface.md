# TPM and rollback floor: interface specification

The calls of the TPM service, and how the hierarchies are sealed before that service exists.

## Interface specification

The NV definitions of the floor, as `TPM2_NV_DefineSpace` parameters, both under `TPM_RH_OWNER`:

```
counter  nvIndex 0x01000022  nameAlg SHA256  dataSize 8
         attributes  COUNTER | POLICYWRITE | AUTHREAD | NO_DA    (PLATFORMCREATE and POLICY_DELETE clear: the TPM refuses them under the owner hierarchy)
         authPolicy  PolicyAuthorize(release_policy_key)
         approved    PolicyCommandCode(NV_Increment) then PolicyPCR(PCR 4 of the enrolled loader), signed per release, platform family and boot path
         approved    PolicyCommandCode(NV_Write), PolicyCommandCode(NV_WriteLock), each then PolicyPCR(PCR 4 of the enrolled loader), signed per release, platform family and boot path
base     nvIndex 0x01000023  nameAlg SHA256  dataSize 8
         attributes  ORDINARY | POLICYWRITE | AUTHREAD | WRITEDEFINE | NO_DA
         authPolicy  PolicyAuthorize(release_policy_key), as the counter
         authValue   empty; written once, then write-locked
on every boot, before using either index:
         TPM2_NV_ReadPublic; the name must equal the name of the definition above, with WRITTEN and WRITELOCKED masked
after first boot, by the installer through tpm:
         TPM2_HierarchyChangeAuth(TPM_RH_OWNER, random) and TPM2_HierarchyChangeAuth(TPM_RH_LOCKOUT, random); neither value kept
```

The release policy key is the P-256 key the build already stages for the device secret (`build_trust_stage.rs:43-57`).

### Interim: sealing the hierarchies before the tpm service exists

Step 1 lands before the tpm service (step 3), so the installer seals the owner and lockout hierarchies through one interim kernel call, `MkTpmOwner`, which is deleted when the service takes the TPM over. Sealing cannot be undone short of a firmware clear, and whoever can do it can lock every other system out of the TPM, so the call is gated more tightly than any existing one:

```
MkTpmOwner(op, flags) -> state word or errno          interim: deleted in step 3
  op STATE   no capability. Returns ownerAuthSet, lockoutAuthSet, and whether the new pair
             exists and passes the name check.
  op SEAL    refused unless, in this order:
             1. the caller is system tier and its attested identity (its measurement in the
                attestation registry, not only its registered name) is that of the installer;
             2. the boot is a live boot;
             3. ownerAuthSet and lockoutAuthSet are both clear (EALREADY otherwise; never attempted);
             4. the kernel TPM2_NV_ReadPublic of both new indices matches their definitions;
             5. flags carries the consent bit, set by the installer only after the person said yes
                to: NØNOS takes ownership of this TPM; another system then needs a firmware TPM
                clear to use it; a clear does not lower the rollback protection of NØNOS.
             6. the TPM implements TPM2_SetPrimaryPolicy (TPM_CAP_COMMANDS; ENOTSUP otherwise).
             Then, in this order, stopping at the first failure and reporting the exact state:
             a. TPM2_SetPrimaryPolicy(TPM_RH_OWNER) to PolicyCommandCode(TPM2_CC_CreatePrimary);
             b. a probe: one key derived through the empty owner password and again through a
                CreatePrimary policy session; the two must be byte-identical, or SEAL stops
                here with both hierarchies still unsealed;
             c. HierarchyChangeAuth on OWNER, then on LOCKOUT, each with 32 fresh bytes from the
                kernel RNG that never leave the kernel and are zeroised after use.
             Nothing is retried.
```

Every key the kernel derives (the machine keys, the device secret, the volume keys and the local-build keys) comes from `TPM2_CreatePrimary` under `TPM_RH_OWNER` ([`src/security/tpm/machine_key/create.rs:39`](../../../src/security/tpm/machine_key/create.rs#L39 "TPM_RH_OWNER"), reused by `src/security/tpm/device_secret/authorized.rs:51`), authorised today by the empty owner password. Changing the owner authorisation alone would refuse every one of those derivations, and the data volume would never open again. The primary policy keeps exactly one command open under the owner hierarchy: after the seal, the kernel creates its primaries through a policy session that satisfies `PolicyCommandCode(CreatePrimary)`. The storage seed does not change, so every derived key keeps its value and no volume is migrated. `NV_UndefineSpace`, `NV_DefineSpace`, `EvictControl`, `HierarchyControl` and `Clear` stay closed.

The loader never takes ownership on its own: after a deliberate clear, for example to hand the TPM to another system, NØNOS boots with the protection of the shadow and seals again only if the person reinstalls and agrees.

The floor shadow, a plaintext field of the data volume header:

```
offset   fixed, in the header plaintext part
magic    u32le 0x5744_4853   /* "SHDW" */
index    u64le               /* highest rollback index accepted by this installation */
```

The bootloader sequence changes in `nonos-bootloader/src/security/tpm_nv/floor_seq.rs`: on finding the old indices and not the new ones, define the new pair and set the new base to the new counter less the old floor; from then on read and increment only the new pair; take the floor as the larger of the TPM floor and the shadow; after verifying a kernel, raise the TPM counter to its index as today. The handoff gains the accepted rollback index.
