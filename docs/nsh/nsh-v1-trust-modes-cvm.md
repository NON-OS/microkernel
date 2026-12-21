# nsh/1 trust modes: confidential VMs

This page covers mode E, the confidential VM, and where NØNOS stands across the modes.

## E. Confidential VM

The CPU encrypts guest memory with a key the hypervisor never sees, and
checks that the hypervisor does not remap or replay guest pages (the
reverse map table on SEV-SNP, the secure EPT on TDX). The CPU measures
the initial guest image at launch and signs a report under a key that
chains to the CPU vendor root ([nsh-v1-cvm.md](nsh-v1-cvm.md),
[nsh-v1-cvm-tdx.md](nsh-v1-cvm-tdx.md)).

Protects against the provider:

- reading or changing guest memory, whether by software or by a DMA
  device;
- launching another image and presenting it as this one: the measurement
  differs and the client refuses (`snp-measurement`, `tdx-measurement`;
  [`userland/nsh_cvm/src/snp/refusal.rs:84`](../../userland/nsh_cvm/src/snp/refusal.rs#L84 "snp-measurement"), [`tdx/refusal.rs:74`](../../userland/nsh_cvm/src/tdx/refusal.rs#L74 "tdx-measurement"));
- answering for the guest from elsewhere: the report binds this handshake
  challenge, which binds the host keys;
- a debuggable guest: the guest policy or TD attributes say so and the
  client refuses (`snp-guest-policy`, `tdx-debug`; [`userland/nsh_cvm/src/snp/refusal.rs:81`](../../userland/nsh_cvm/src/snp/refusal.rs#L81 "snp-guest-policy"), [`tdx/refusal.rs:72`](../../userland/nsh_cvm/src/tdx/refusal.rs#L72 "tdx-debug")).

Does not protect against:

- **anything the guest hands the provider**: the virtual disk, the
  network and the console are the provider. The guest must encrypt its
  disk with a key the provider cannot derive, and the provider sees every
  packet. nsh encrypts the session; the disk key must come from the CPU
  (an SEV-SNP derived key bound to the measurement) or from the operator
  over an attested session, never from a virtual TPM the provider runs;
- **the clock**: time comes from the provider. Expiry and revocation
  freshness checked against the guest clock can be held back;
- **side channels and faults**: published attacks on SEV-SNP and TDX
  single-step the guest, observe ciphertext, inject interrupts or exploit
  firmware faults. The client refuses a TCB below the minimum its policy
  names, which is the only defence a check can give;
- **the CPU vendor**: the vendor root signs every report. A vendor that
  signs a false report, or loses its keys, defeats this mode.

## Where NØNOS stands

| Mode | State |
|---|---|
| A, B | Served. The client checks the boot chain and the enrolment; the EK certificate is checked by `nsh-enrol` at enrolment ([`tools/nsh-enrol/src/credential.rs:56`](../../tools/nsh-enrol/src/credential.rs#L56 "credential")). |
| C | Served, and indistinguishable from A and B to the client. It offers no protection from the provider. |
| D | Refused by the host itself ([`userland/capsule_nsh_front/src/unready.rs:52`](../../userland/capsule_nsh_front/src/unready.rs#L52 "Unattested")). |
| E | The client half exists: `nsh_cvm` checks SEV-SNP reports and TDX quotes against pinned vendor keys ([`userland/nsh_cvm/src/snp/chain.rs:17-19`](../../userland/nsh_cvm/src/snp/chain.rs#L17-L19 "pinned"), [`tdx/pck.rs:18-20`](../../userland/nsh_cvm/src/tdx/pck.rs#L18-L20 "pinned")), proved on recorded hardware evidence ([`userland/nsh_cvm_proofs/src/lib.rs:17`](../../userland/nsh_cvm_proofs/src/lib.rs#L17 "vectors")). The `NONOSATT` version 6 document carries neither. The kernel detects a plain SEV guest (`SEV_STATUS`, [`src/memory/encryption/sme/constants.rs:18-20`](../../src/memory/encryption/sme/constants.rs#L18-L20 "SEV_STATUS")), but it does not validate its pages or speak through a GHCB, which SEV-SNP needs, nor make the TDCALLs TDX needs. A NØNOS confidential VM needs that kernel work and hardware with SEV-SNP or TDX to run it on. |

An operator who needs protection from the provider today runs mode A or B
on hardware whose firmware was enrolled under the control of the operator,
and keeps the physical attacks of modes A and B in the threat model.
