# Security

`src/security/` decides whether a capsule may run and with what authority. It verifies the signed manifest against the publisher certificate, computes the capability word the capsule installs with, and admits the image by a v5 Poseidon path (`NZKPATH2`) that must fold to a root the kernel holds; no STARK proof is checked per capsule ([`src/security/capsule_attest/path.rs:16-22`](../../src/security/capsule_attest/path.rs#L16-L22 "NZKPATH2")). It also holds the TPM transport, the boot checks, hardening and monitoring.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    spawn["capsule spawn preflight"]:::ring0
    elf["capsule ELF, manifest,<br/>trailer"]:::trusted
    measure["measure: BLAKE3 of ELF"]:::ring0
    manifest["verify_with_publisher_measured"]:::ring0
    caps["install_caps<br/>image ceiling"]:::ring0
    gate["attest_gate"]:::ring0
    root["kernel policy root<br/>baked, 32 bytes"]:::trusted
    fold["verify_v5: fold path"]:::ring0
    refuse["SpawnError"]:::refused
    spawn -->|reads| elf
    spawn -->|once per spawn| measure
    measure -->|payload digest| manifest
    manifest -->|grant word| caps
    caps -->|within ceiling| gate
    gate -->|trailer, digest, caps| fold
    root -->|compared with| fold
    manifest -->|signature, ceiling, payload| refuse
    fold -->|no match or malformed| refuse
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The manifest and the capability word

The spawn preflight measures the image once; the manifest payload hash and the attestation digest are the same BLAKE3 of the same bytes ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:49-55`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L49-L55 "measure")). `verify_with_publisher_measured` checks, in order, the certificate binding, the namespace, the ceiling from the publisher certificate, a publisher signature under every algorithm the policy requires, the payload digest, the target triple, the declared endpoints, and the grant ([`src/security/capsule_manifest/verify/publisher.rs:72-84`](../../src/security/capsule_manifest/verify/publisher.rs#L72-L84 "check_grant")). Revoked or unknown publisher keys are skipped, and the last error is returned when none verifies ([`src/security/capsule_manifest/verify/dispatch.rs:29-41`](../../src/security/capsule_manifest/verify/dispatch.rs#L29-L41 "publisher_key_id_revoked")).

The word the capsule installs with is the required bits plus the optional bits the grant names, and nothing else:

[`src/security/capsule_manifest/verify/caps_bits.rs:45-47`](../../src/security/capsule_manifest/verify/caps_bits.rs#L45-L47 "install_caps")
```rust
pub(crate) const fn install_caps(required: u64, optional: u64, granted: u64) -> u64 {
    required | (optional & granted)
}
```

`within_ceiling` refuses a manifest whose required or optional bits leave the certificate ceiling, and `grant_within_manifest` a grant outside what the manifest declares ([`src/security/capsule_manifest/verify/caps_bits.rs:29-36`](../../src/security/capsule_manifest/verify/caps_bits.rs#L29-L36 "within_ceiling")). The word must then sit under the image ceiling, or the spawn is refused `ImageCeiling` ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:69-74`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L69-L74 "ImageCeiling")).

## Admission by path

`attest_gate` refuses an empty trailer, then calls `verify_capsule_digest` with the measured digest and the required capabilities ([`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:33-39`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L33-L39 "verify_capsule_digest")). The vendor root is tried first and always; enrolled developer roots and the local root of the machine are tried only after it refuses, so a local key never shadows the vendor answer ([`src/security/capsule_attest/verify.rs:44-72`](../../src/security/capsule_attest/verify.rs#L44-L72 "enrolled_roots")). The vendor root is a 32-byte file baked into `.rodata`, or a linked piece refused unless it is 32 bytes ([`src/security/capsule_attest/policy_root.rs:26-40`](../../src/security/capsule_attest/policy_root.rs#L26-L40 "ROOT")).

The gate builds the leaf context itself from the digest, the capabilities and the policy epoch, never from the trailer, and folds the eight siblings at the slot the trailer names:

[`src/security/capsule_attest/path.rs:71-83`](../../src/security/capsule_attest/path.rs#L71-L83 "MAGIC_V5")
```rust
    let ctx = capsule_context(digest, granted_caps, POLICY_EPOCH);
    if trailer.starts_with(&MAGIC_V5) {
        return if verify_v5(policy, Kind::Capsule, &ctx, trailer) {
            Ok(*digest)
        } else {
            Err(AttestError::Rejected)
        };
    }
    #[cfg(feature = "nonos-dev-attest")]
    if trailer.starts_with(&nonos_attest_path::MAGIC_V4) {
        return dev_v4(trailer, digest, &ctx, policy);
    }
    Err(AttestError::Malformed)
```

A v5 trailer is 266 bytes: the magic, a depth byte of 8, eight 32-byte siblings and a slot byte, with the slot also bound into the leaf ([`nonos-attest-path/src/v5/path.rs:35-39`](../../nonos-attest-path/src/v5/path.rs#L35-L39 "LEN_V5")). The v4 path-and-STARK form opens only under `nonos-dev-attest`, which a release build refuses at compile time ([`src/profile_guards.rs:47`](../../src/profile_guards.rs#L47 "nonos-dev-attest")). An acceptance is remembered in `admission_cache` under the trailer, digest, capabilities and root, so a changed image misses ([`src/security/capsule_attest/path.rs:37-58`](../../src/security/capsule_attest/path.rs#L37-L58 "remember")). The kernel and loader slots differ: a release loader refuses a v5 kernel trailer without a proof ([`nonos-boot-measure/src/gate/membership.rs:63-69`](../../nonos-boot-measure/src/gate/membership.rs#L63-L69 "ProofRequired")). [STARK attestation](../security/stark-attestation.md) has the tree and the trailer format.

## Interfaces

| Item | Where | What it does |
|---|---|---|
| `verify_with_publisher` | [`src/security/capsule_manifest/verify/publisher.rs:32`](../../src/security/capsule_manifest/verify/publisher.rs#L32 "verify_with_publisher") | Measure the payload, then the measured variant. |
| `verify_capsule_attestation` / `verify_capsule_digest` | [`src/security/capsule_attest/verify.rs:33`](../../src/security/capsule_attest/verify.rs#L33 "verify_capsule_attestation") / [`:44`](../../src/security/capsule_attest/verify.rs#L44 "verify_capsule_digest") | The admission gate, by ELF or by digest; returns the measurement and the authority. |
| `measure` | [`src/security/capsule_attest/measure.rs:26`](../../src/security/capsule_attest/measure.rs#L26 "measure") | `blake3::hash(elf)`, fed a serve unit at a time so shootdowns are answered. |
| `transact` | [`src/security/tpm/transport/dispatch.rs:38`](../../src/security/tpm/transport/dispatch.rs#L38 "transact") | One TPM command over FIFO or CRB, under one lock so two callers never share a doorbell. |
| `ak_sign` | [`src/security/tpm/enroll/ak_calls.rs:40`](../../src/security/tpm/enroll/ak_calls.rs#L40 "ak_sign") | Sign with the attestation key. |
| `parse_quote` | [`src/security/tpm/quote/response.rs:37`](../../src/security/tpm/quote/response.rs#L37 "parse_quote") | Parse a PCR quote. |
| `machine_key::derive` | [`src/security/tpm/machine_key/derive.rs:43`](../../src/security/tpm/machine_key/derive.rs#L43 "derive") | A labelled key from the TPM-held machine key. |

The subtree also holds `nonos_id_cert/` and `nonos_trust_anchor/` (publisher certificates), `dev_roots/` and `local_build/` (enrolled and local roots), `image_ceiling/`, `boot/`, `hardening/`, `workbench/` and the `*_capsule/` clients for crypto, entropy, keyring and market ([`src/security/mod.rs`](../../src/security/mod.rs)). `security/crypto/` is a local helper, not `src/crypto`.

## Limits

- `kernel_attest.rs` holds the self-attestation check of the bootloader, and nothing in the kernel calls it ([`src/security/kernel_attest.rs:23`](../../src/security/kernel_attest.rs#L23 "Nothing")).
- The known gaps are on [Protections and limits](../security/protections-and-limits.md); SEC-1 (a threat model for each part) and SEC-6 (holes.md at zero open HIGH) are open ([security rows](../release/0.9.4/security.md)).

## Check it yourself

```
cargo test --manifest-path nonos-attest-path/Cargo.toml v5
cargo test --manifest-path userland/kernel_proofs/Cargo.toml security::
cargo test --manifest-path userland/kernel_proofs/Cargo.toml capsule_verify
```

See also [Boot chain and signatures](../security/boot-chain-and-signatures.md), [Measured boot and the TPM](../security/measured-boot-and-tpm.md), [capabilities](capabilities.md) and [crypto](crypto.md).
