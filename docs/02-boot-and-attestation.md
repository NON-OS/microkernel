# 2. Boot and attestation

The loader, `nonos-bootloader`, is a UEFI application. Before it jumps to the
kernel it checks the signature of the kernel image, the rollback floor and
the membership of the kernel measurement under the boot root, measures the
admitted kernel into the TPM, and hands the verdicts to the kernel. One
function runs the steps in order ([`nonos-bootloader/src/entry/pipeline.rs:31`](../nonos-bootloader/src/entry/pipeline.rs#L31 "run_verified_boot")).

## 2.1 The steps

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    box rgb(248,249,251) the boot path
    participant F as UEFI firmware
    participant L as nonos-bootloader
    participant T as TPM
    participant K as kernel
    end
    F->>L: start the loader
    L->>L: run_kernel_load, read kernel.bin
    L->>L: run_crypto_verification: BLAKE3 hash, hybrid signature<br/>over hash and rollback_index, Merkle path and STARK
    L->>T: check_rollback, inside run_crypto_verification: read the floor
    L->>L: attest_kernel, refuse a kernel not enrolled
    L->>T: when measured boot is active, extend PCR 9
    L->>L: run_elf_parse
    Note over L,T: a late change of mode runs these steps again
    L->>T: commit_rollback, raise the floor when the release approves this PCR 4
    L->>K: run_handoff_prepare, verdicts and the policy
    Note over L,T: any refused step: fatal_reset, no jump
```

## 2.2 The signature

The loader takes one signature format: Ed25519 and ML-DSA-65 together. An
image whose footer names any other algorithm fails validation ([`image.rs:69`](../nonos-bootloader/src/image_format/validate/image.rs#L69 "validate_algorithm_consistency"))
and is treated as unsigned. Both signatures must verify (`ed_ok && pq_ok`, [`nonos-bootloader/src/kernel_verify/signature_hybrid.rs:45`](../nonos-bootloader/src/kernel_verify/signature_hybrid.rs#L45 "ed_ok && pq_ok"))
and each signer must be the key the loader carries ([`signature_policy.rs:29`](../nonos-bootloader/src/kernel_verify/signature_policy.rs#L29 "policy_identity_ok")).
The signed message is the 32-byte BLAKE3 kernel hash followed by the
rollback index as 4 little-endian bytes ([`signature_message.rs:17`](../nonos-bootloader/src/kernel_verify/signature_message.rs#L17 "signed_kernel_message")).

Every mode but Development resets the machine on a missing or invalid
signature ([`error.rs:35`](../nonos-bootloader/src/boot/crypto/signature/error.rs#L35 "kernel not signed"),
[`error.rs:56`](../nonos-bootloader/src/boot/crypto/signature/error.rs#L56 "kernel signature invalid"),
[`mode.rs:53`](../nonos-bootloader/src/menu/types/mode.rs#L53 "requires_signature")).
Development needs a loader built with `dev-mode`, F12 held and Secure
Boot off or unreadable ([`nonos-bootloader/src/entry/dev.rs:23`](../nonos-bootloader/src/entry/dev.rs#L23 "dev_override")).
The boot menu does not offer it.

## 2.3 Attestation

`attest_kernel` resets the machine in every mode, Development included, when
the kernel measurement is not enrolled under the boot root ([`kernel_gate.rs:53`](../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L53 "fatal_reset")).
An image without a production footer carries no trailer, so it never boots.
A release loader checks the Merkle path and the STARK proof of a v4
trailer. A loader built with `dev-attest`, which every `dev-mode` loader is,
also accepts a trailer with the path and no proof (v1 and v5)
([`trailer.rs:32`](../nonos-bootloader/src/kernel_verify/trailer.rs#L32 "dev-attest")).
The proof system is [STARK attestation](security/stark-attestation.md).

## 2.4 Measured boot

When measured boot is active, the admitted kernel is measured into PCR 9 ([`pcr.rs:18`](../nonos-bootloader/src/security/tpm_types/pcr.rs#L18 "PCR_KERNEL")):
SHA-256 of the 32-byte kernel hash followed by the 32-byte kernel root ([`kernel_pcr.rs:37`](../nonos-bootloader/src/boot/attestation/kernel_pcr.rs#L37 "measure_kernel")).
A late choice that changes the mode runs the checks again; the kernel is
measured once, after the last of them. A failed or skipped extend is not fatal; a key sealed
to the release value of PCR 9 then does not unseal.

## 2.5 The rollback floor

The rollback index comes from the footer ([`nonos-bootloader/src/boot/crypto/rollback/check.rs:47`](../nonos-bootloader/src/boot/crypto/rollback/check.rs#L47 "rollback_index"))
and is part of the signed message ([`signature.rs:41`](../nonos-bootloader/src/kernel_verify/signature.rs#L41 "signed_kernel_message")).
The floor is held in the TPM under the release policy key built into the
loader, with an unauthenticated shadow on the data volume ([`nonos-bootloader/src/boot/crypto/rollback/floor.rs:34`](../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L34 "enforce_floor")).
A loader built without that key reads no TPM floor.

| Case | Result |
|---|---|
| index below the floor | reset, except in Development, which boots ([`nonos-bootloader/src/boot/crypto/rollback/floor.rs:104`](../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L104 "rollback index below the floor")) |
| TPM floor base deleted, its counter left | reset, except in Development ([`nonos-bootloader/src/boot/crypto/rollback/floor.rs:85`](../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L85 "stopped")) |
| TPM pair of another system or release key, or written and unreadable; or a silent TPM with a floor shadow on the disk | reset, except in Development and Recovery ([`nonos-bootloader/src/boot/crypto/rollback/floor.rs:85`](../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L85 "stopped")) |
| Hardened or NetworkIsolated, no TPM floor readable | reset ([`nonos-bootloader/src/boot/crypto/rollback/floor.rs:85`](../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L85 "stopped"), [`mode.rs:57`](../nonos-bootloader/src/menu/types/mode.rs#L57 "requires_tpm")) |
| no TPM floor, a shadow on the data volume | held to the shadow |
| no TPM floor, no shadow, another mode | boots; an older signed kernel would boot too |

After the checks the loader raises the TPM floor to the index of this image ([`nonos-bootloader/src/boot/crypto/rollback/commit.rs:29`](../nonos-bootloader/src/boot/crypto/rollback/commit.rs#L29 "commit_rollback")),
only when the release approves this boot path (PCR 4) in
`\EFI\nonos\floor.approval`. Without that approval the floor is held, not
raised, in every mode. A raise the TPM refuses resets Hardened and
NetworkIsolated and only warns in other modes ([`raise.rs:35`](../nonos-bootloader/src/boot/crypto/rollback/raise.rs#L35 "raise_failed")).

## 2.6 Limits

- Development, reached when F12 is held and Secure Boot reads as off or
  cannot be read, boots a kernel with a missing or invalid signature, whose
  rollback index is then unsigned and not held to the floor.
- A `dev-attest` loader admits a kernel on its Merkle path alone, with no
  STARK proof, in every mode.
- Without a release approval for this boot path, the TPM floor is never
  raised, in any mode.
- Without a TPM, or in a loader built without the release policy key,
  rollback protection outside Hardened and NetworkIsolated rests on the
  shadow, or is off. Whoever can write the data volume can change the
  shadow.
- When measured boot is not active, or the extend fails, PCR 9 holds no
  kernel measurement and the boot goes on.

## 2.7 Check it yourself

```
make dev-image      # a signed development image for a dev-mode loader
make dev-boot       # the loader prints each step on the serial console
make selftest       # three boots that try what an attacker would
```

The boot screen and the serial log name each step and its verdict. More:
[boot chain](security/boot-chain-and-signatures.md),
[measured boot](security/measured-boot-and-tpm.md),
[rollback](security/rollback-protection.md),
[boot handoff](kernel/boot-handoff.md),
[capsule spawn](kernel/processes-and-spawn.md).
