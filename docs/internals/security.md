# security

`src/security/` enforces the capsule trust chain: it verifies the manifest and the attestation of a capsule, computes the capability word the capsule installs with, drives the TPM-backed roots, runs secure boot, and keeps the runtime hardening and monitoring. It is the module that decides whether a capsule is allowed to run and with what authority: the gate the spawn path in [kernel_core](kernel-core.md) consults before any capsule becomes a process.

The one function that produces a capsule authority is `install_caps`: the word is the required bits, plus the optional bits that were both declared and granted, and nothing else.

## Verifying a capsule before it runs

```mermaid
flowchart TB
    spawn["kernel_core spawn_verified"] --> verify["verify_with_publisher<br/>capsule_manifest/verify/publisher.rs:32"]
    verify --> sig["signed region check<br/>verify/dispatch.rs:17 (crypto verify)"]
    verify --> caps["install_caps<br/>verify/caps_bits.rs:45"]
    caps --> word["the capability word (required | (optional & granted))"]
    spawn --> attest["verify_capsule_attestation<br/>capsule_attest/verify.rs:33"]
    attest --> measure["measure = blake3(elf)<br/>capsule_attest/measure.rs:26"]
    attest --> root["against a policy root"]
    tpm["TPM: CRB transport, AK/EK, quote, machine key"] --> attest
    tpm --> volume["fs volume key sealing"]
```

The spawn path verifies the manifest against the publisher certificate (a crypto signature check), and `install_caps` derives the capability word. In parallel the capsule attestation is checked: the image is measured (a BLAKE3 hash of the ELF) and proven against a policy root, with the TPM providing the hardware root: attestation keys, PCR quotes and the machine key that seals the data volume.

## The subtree

```
src/security/
  capsule_manifest/   decode + verify a capsule manifest
    verify/           caps_bits (install_caps), signed_region, cert_binding, capsule_id
    schema/, decode/
  capsule_attest/     verify, measure (blake3 of the ELF), against_root, policy_root
  tpm/                CRB transport, AK/EK enroll, PCR quote, machine_key, device_secret
  attest_doc/, attest_policy/, attest_registry/
  nonos_id_cert/, nonos_trust_anchor/, dev_roots/, image_ceiling/
  crypto/             a thin security-local helper (constant_time, trusted_keys): not src/crypto
  boot/               firmware, secure_boot, loader_check, slots
  hardening/          memory_encryption, memory_sanitization, spectre/speculation mitigations
  monitoring/, observability/, policy/, quantum/pqc/, zerostate/
  *_capsule/          crypto/entropy/keyring/market IPC capsule clients
```

## Key items

| Item | Where | What it does |
|---|---|---|
| `install_caps` | [`src/security/capsule_manifest/verify/caps_bits.rs:45`](../../src/security/capsule_manifest/verify/caps_bits.rs#L45 "install_caps") | The capability word: `required | (optional & granted)`. |
| `verify_with_publisher` | [`src/security/capsule_manifest/verify/publisher.rs:32`](../../src/security/capsule_manifest/verify/publisher.rs#L32 "verify_with_publisher") | Verify a manifest against its publisher cert. |
| signed-region check | [`src/security/capsule_manifest/verify/dispatch.rs:21`](../../src/security/capsule_manifest/verify/dispatch.rs#L21 "asymmetric") | Uses `crypto::asymmetric` to verify the signed region. |
| `verify_capsule_attestation` | [`src/security/capsule_attest/verify.rs:33`](../../src/security/capsule_attest/verify.rs#L33 "verify_capsule_attestation") | Prove a capsule image against a policy root. |
| `measure` | [`src/security/capsule_attest/measure.rs:26`](../../src/security/capsule_attest/measure.rs#L26 "measure") | The capsule image digest: `blake3::hash(elf)`. |
| `transact` (TPM) | [`src/security/tpm/mod.rs:41`](../../src/security/tpm/mod.rs#L41 "transact") | The TPM command transport (CRB driver under `crb/`). |
| `ak_sign` / `ak_public` | [`src/security/tpm/enroll/ak_calls.rs:40`](../../src/security/tpm/enroll/ak_calls.rs#L40 "ak_sign") / `:31` | Attestation-key sign and public read. |
| `parse_quote` | [`src/security/tpm/quote/response.rs:37`](../../src/security/tpm/quote/response.rs#L37 "parse_quote") | Parse a TPM PCR quote. |

## Wiring

- **Calls into:** [crypto](crypto.md) heavily: the manifest signed-region check, the BLAKE3 measurement, constant-time comparisons and HMAC. It measures [elf](elf.md) images (and the manifest/attest checks gate whether an ELF is loaded at all).
- **Called by:** [kernel_core](kernel-core.md) spawn (`capsule_spawn` preflight and load), the [syscall](syscall.md) capsule-verify handlers, and the capsule boot of init in [userspace](userspace.md).
- **Called back by [fs](fs.md):** the encrypted volume seals its key to `security::tpm::machine_key` and `security::keyring_capsule`.

## See also

- [Security](../security/README.md) and [Protections and limits](../security/protections-and-limits.md): the behavior and the known gaps.
- [Boot chain and signatures](../security/boot-chain-and-signatures.md) and [Measured boot and the TPM](../security/measured-boot-and-tpm.md).
- [capabilities](capabilities.md): the bits `install_caps` composes.
- [crypto](crypto.md): the signatures and hashes underneath, and where STARK attestation actually lives.
