# nsh/1 host attestation: boot chain, DMA and registry

This page covers steps 5 to 7: the boot chain, the DMA posture and the registry entries.

### Step 5: the boot chain

In [nsh-v1-attest-boot.md](nsh-v1-attest-boot.md).

### Step 6: DMA

All of these must hold, else `dma` ([`userland/nsh_attest/src/steps/dma.rs:25`](../../userland/nsh_attest/src/steps/dma.rs#L25 "present")):

- `iommu_vendor` is not 0 (an IOMMU is present);
- `iommu_enforcing` is 1;
- `unconfined_grants` is 0;
- `identity_devices` is 0.

All four values are bound into the `extraData` of the quote
([`src/security/attest_doc/binding.rs:71-73`](../../src/security/attest_doc/binding.rs#L71-L73 "dma")).

### Step 7: the registry

The entries come from `HOST_PROOF` ([nonosatt-v6.md](nonosatt-v6.md),
"Registry entries").

1. The entries fold to the `registry_root` of the document, and their measurements,
   that of the firmware entry aside, give its `release_set`; else `registry`
   ([`userland/nsh_attest/src/steps/registry.rs:65`](../../userland/nsh_attest/src/steps/registry.rs#L65 "fold"), [`userland/nsh_attest/src/steps/registry.rs:53`](../../userland/nsh_attest/src/steps/registry.rs#L53 "set_of")).
   The root is bound by the quote ([`src/security/attest_doc/binding.rs:69`](../../src/security/attest_doc/binding.rs#L69 "registry_root")).
2. `registry_complete` is 1, else `registry-complete`. The flag is not
   bound into the quote and is not the evidence: the kernel quotes only
   when its registry is complete, checked before and after the quote, and
   so always writes 1 ([`userland/nsh_attest/src/steps/registry.rs:68`](../../userland/nsh_attest/src/steps/registry.rs#L68 "registry_complete"),
   [`src/security/attest_doc/produce.rs:43`](../../src/security/attest_doc/produce.rs#L43 "registry_complete"),
   [`src/security/attest_doc/produce.rs:60`](../../src/security/attest_doc/produce.rs#L60 "registry_complete"),
   [`src/security/attest_doc/produce.rs:71`](../../src/security/attest_doc/produce.rs#L71 "registry_complete")).
3. `capsule_count` equals the number of entries sent, else
   `capsule-count` ([`userland/nsh_attest/src/steps/registry.rs:71`](../../userland/nsh_attest/src/steps/registry.rs#L71 "capsule_count")). `capsule_count` is not bound into the quote; the
   entries are, through the root.
4. The authority byte of every entry is 0 (vendor), Network or not, else
   `not-vendor` ([`userland/nsh_attest/src/steps/registry.rs:74`](../../userland/nsh_attest/src/steps/registry.rs#L74 "VENDOR")). This matches the rule of step 5 that the capsules of PCR 14 are all
   kind 1.
5. Every entry holding Network (bit 2 of the capability mask) has the
   `nsh.front` measurement of the release or one in its network set,
   else `network-capsule` ([`userland/nsh_attest/src/steps/registry.rs:32`](../../userland/nsh_attest/src/steps/registry.rs#L32 "NETWORK"), [`userland/nsh_attest/src/steps/registry.rs:78`](../../userland/nsh_attest/src/steps/registry.rs#L78 "listed")).
6. Exactly one entry holding Network has the `nsh.front` measurement, else
   `front` ([`userland/nsh_attest/src/steps/registry.rs:83`](../../userland/nsh_attest/src/steps/registry.rs#L83 "front")).

A record checked offline carries no entries. Step 7 then binds only the
root, through the quote ([nsh-v1-record-check.md](nsh-v1-record-check.md), "Checking a record offline";
[`userland/nsh_client/src/nonos.rs:51`](../../userland/nsh_client/src/nonos.rs#L51 "entries")).

`nsh-enrol/1`, the client policy, the client split of the steps and
enrolment are in [nsh-v1-enrol.md](nsh-v1-enrol.md).
