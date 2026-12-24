# Post-quantum cryptography

Outside Development mode, the kernel and every capsule signed for distribution must carry an ML-DSA-65 signature that verifies beside the Ed25519 one, and their attestation paths rest on hashes alone. The root of the loader rests on a P-256 boot-root record, and a program built on this machine carries a keyed BLAKE3 tag instead of a signature. The links off the machine, the wallet keys, the TPM keys and the device policy key are classical, and [What is still classical](post-quantum-limits.md) says what an attacker with a quantum computer could do against each. Part of [Security](README.md).

| Primitive | Where it is used | Post-quantum or classical | Code |
|---|---|---|---|
| Ed25519 and ML-DSA-65, both required | NONOS ID certificates and capsule manifests, at spawn | post-quantum while ML-DSA-65 holds | [`policy.rs:28`](../../src/security/nonos_id_cert/policy.rs#L28 "NONOS_PRODUCTION_POLICY") |
| Ed25519 and ML-DSA-65, both required | the kernel image, checked by the loader | post-quantum while ML-DSA-65 holds | [`nonos-bootloader/src/kernel_verify/signature_hybrid.rs:45`](../../nonos-bootloader/src/kernel_verify/signature_hybrid.rs#L45 "signature_valid") |
| Poseidon path and STARK proof (v4 trailer) | the kernel and loader slots | hash-based | [`membership.rs:71`](../../nonos-boot-measure/src/gate/membership.rs#L71 "parse_v4") |
| Poseidon path, no proof (v5 trailer) | every capsule, at spawn | hash-based | [`path.rs:72`](../../src/security/capsule_attest/path.rs#L72 "MAGIC_V5") |
| Keyed BLAKE3 tag | a program built on this machine | symmetric, no public key | [`trailer.rs:43`](../../src/security/local_build/trailer.rs#L43 "tag") |
| X-Wing (ML-KEM-768 with X25519) | shielded notes; the Mesh pairing and nsh/1 (library and specification only) | post-quantum while ML-KEM-768 holds | [`notes/README.md:19`](../../userland/shield_core/src/notes/README.md#L19 "ML-KEM-768") |
| ML-KEM in the kernel | nowhere: no profile builds it | not built | [`pqc/mod.rs:21`](../../src/crypto/pqc/mod.rs#L21 "mlkem768") |
| BLAKE3, SHA-256, SHA3-256, SHA-512, Poseidon, Poseidon2 | measurements, record digests, tags, trees | hash-based | [Hashes](#hashes) |
| ChaCha20-Poly1305 | each sector of the data volume | symmetric | [`seal.rs:46`](../../src/fs/cryptoblock/seal.rs#L46 "aead_encrypt") |
| X25519 and P-256 key exchange | TLS in `nonos_tls`, Tor circuits, Nym packets | classical | [`ext_groups.rs:28`](../../userland/nonos_tls/src/ext_groups.rs#L28 "GROUP_X25519") |
| RSA, ECDSA P-256, P-384 and Ed25519 | certificate and directory signatures | classical | [`link.rs:21`](../../userland/nonos_tls/src/verify_link/link.rs#L21 "verify_link") |
| ECDSA secp256k1 | the wallet keys | classical | [`wallet_import.rs:41`](../../userland/capsule_keyring/src/server/handlers/wallet_import.rs#L41 "Secp256k1Eth") |
| ECDSA P-256 | the device policy key: boot-root record and approvals | classical | [`key.rs:27`](../../src/security/boot/loader_check/key.rs#L27 "signed") |
| ECDSA P-256 and RSA-2048 | TPM attestation and endorsement keys | classical | [`ek_calls.rs:40`](../../src/security/tpm/enroll/ek_calls.rs#L40 "Rsa2048") |

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    Release["release keys"] -->|"Ed25519 and ML-DSA-65"| Loader["loader"]
    Loader -->|"checks signature and STARK"| Kernel["kernel"]
    Policy["device policy key"] -->|"ECDSA P-256 record"| Kernel
    Kernel -->|"checks loader slot"| Loader
    Anchor["trust anchor and publisher"] -->|"Ed25519 and ML-DSA-65"| Kernel
    Kernel -->|"v5 Poseidon path"| Capsule["capsule"]
    Kernel -->|"keyed BLAKE3 tag"| Local["local build"]
    Kernel -->|"one signature fails"| Refused["refused"]
    class Kernel ring0
    class Capsule,Local ring3
    class Release,Anchor,Policy trusted
    class Refused refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## Signatures: Ed25519 and ML-DSA-65, both required

The production policy names both algorithms as required ([`src/security/nonos_id_cert/policy.rs:27-29`](../../src/security/nonos_id_cert/policy.rs#L27-L29 "NONOS_PRODUCTION_POLICY")):

```rust
// nonos-production policy: hybrid Ed25519 + ML-DSA-65, both required.
pub const NONOS_PRODUCTION_POLICY: SignaturePolicy<'static> =
    SignaturePolicy { required: &[AlgId::Ed25519, AlgId::MlDsa65] };
```

The spawn path passes it twice: to `verify_id_cert` for the certificate and to `verify_with_publisher_measured` for the manifest ([`preflight.rs:40`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L40 "NONOS_PRODUCTION_POLICY"), [`preflight.rs:62`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L62 "NONOS_PRODUCTION_POLICY")). The certificate is refused unless it carries a trust-anchor signature for every required algorithm, and each one is then checked ([`src/security/nonos_id_cert/verify/mod.rs:45-51`](../../src/security/nonos_id_cert/verify/mod.rs#L45-L51 "all_checked")). The manifest is checked under each required algorithm in turn, before its payload hash ([`src/security/capsule_manifest/verify/publisher.rs:50-53`](../../src/security/capsule_manifest/verify/publisher.rs#L50-L53 "sig_policy")). A capsule with a valid Ed25519 signature and a missing or bad ML-DSA-65 one does not start.

The loader holds the kernel to the same rule. It refuses a signature bundle whose two key ids are not the compiled-in Ed25519 and ML-DSA-65 keys, then sets `signature_valid` only when both verify ([`nonos-bootloader/src/kernel_verify/signature_policy.rs:36-43`](../../nonos-bootloader/src/kernel_verify/signature_policy.rs#L36-L43 "get_nonos_key_id"), [`nonos-bootloader/src/kernel_verify/signature_hybrid.rs:39-41`](../../nonos-bootloader/src/kernel_verify/signature_hybrid.rs#L39-L41 "ed_ok")). The signed message, the BLAKE3 hash of the kernel and its rollback index, and the bundle layout are on [Boot chain and signatures](boot-chain-and-signatures.md).

ML-DSA-65 is the FIPS 204 parameter set, compiled from the pinned PQClean C in `third_party/pqclean` by the kernel, the loader, `nonos-sign` and the userland crate `nonos-mldsa65` alike ([`nonos-mldsa65/README.md:3-7`](../../nonos-mldsa65/README.md#L3-L7 "FIPS")). `nonos-sign` makes the trust-anchor policy, the certificates and the manifests, all hybrid-signed ([`nonos-sign/README.md:10-12`](../../nonos-sign/README.md#L10-L12 "ML-DSA-65")). On the Mac release path the build host holds only the two public keys and the release signer signs the kernel with both ([`docs/apple/release-signing.md:11-13`](../apple/release-signing.md#where-each-step-runs "ML-DSA-65"), [`docs/apple/release-signing.md:47-50`](../apple/release-signing-build.md#2-signing-the-kernel-on-the-release-signer-mac "mldsa65")).

Row F-9 models the admission chain in Lean: with either scheme unforgeable, an admitted capsule was signed by the key holders, so one scheme holding is enough; the row is partial, since the Rust does not extract as written ([`docs/release/0.9.4/formal.md:17`](../release/0.9.4/formal.md#094-rows-formal-verification "F-9")).

## Programs built on this machine

A program built on this machine carries no signature. Its trailer is `NLOCALK1`, the local root and a BLAKE3 tag keyed with a key the kernel derives from the TPM machine key, or draws at random for one boot when there is no TPM ([`src/security/local_build/trailer.rs:43-47`](../../src/security/local_build/trailer.rs#L43-L47 "new_keyed"), [`src/security/local_build/identity.rs:45-52`](../../src/security/local_build/identity.rs#L45-L52 "derive_for_kernel")). `sign` refuses any capability outside `LOCAL_CEILING`, which is CoreExec, IPC, Memory and FileSystem ([`src/security/local_build/sign.rs:42-43`](../../src/security/local_build/sign.rs#L42-L43 "LOCAL_CEILING"), [`src/security/local_build/rules_admit.rs:39`](../../src/security/local_build/rules_admit.rs#L39 "LOCAL_CEILING")). The tag is checked only under a root a person enrolled on this machine ([`src/security/capsule_attest/against_root.rs:44-46`](../../src/security/capsule_attest/against_root.rs#L44-L46 "MAGIC")), and the spawn holds the result to the same ceiling and to the caller ([`local_child.rs:50-57`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L50-L57 "local_admit")). The tag has no public key: only the kernel that holds the key can make or check one ([`trailer.rs:17-18`](../../src/security/local_build/trailer.rs#L17-L18 "trailer")).

## STARK attestation of the kernel and the loader

The kernel and loader slots carry a v4 trailer: a Poseidon path to the enrolled root and a STARK proof of the same slot. `check` folds the path and then runs the proof through `verify_slot`; on a build without `dev-attest`, a release, a v5 path that comes without a proof is refused ([`nonos-boot-measure/src/gate/membership.rs:62-77`](../../nonos-boot-measure/src/gate/membership.rs#L62-L77 "ProofRequired")):

```rust
fn check(root: &[u8; 32], kind: Kind, ctx: &[u8], trailer: &[u8]) -> Result<(), BootError> {
    if trailer.starts_with(&MAGIC_V5) {
        #[cfg(feature = "dev-attest")]
        return nonos_attest_path::verify_v5(root, kind, ctx, trailer)
            .then_some(())
            .ok_or(BootError::Path);
        #[cfg(not(feature = "dev-attest"))]
        return Err(BootError::ProofRequired);
    }
```

`verify_slot` reads the proof format from its header and accepts format 8 and, until every enrolled trailer is proved again, format 7 ([`nonos-boot-measure/src/gate/slot.rs:23-30`](../../nonos-boot-measure/src/gate/slot.rs#L23-L30 "ACCEPTED")). `nonos-stark-enroll` proves kernel and loader slots as v4 trailers and, unless `NONOS_ENROLL_PATHS=1` asks for the path-only trailers of a development image, refuses to emit one the boot would refuse ([`nonos-stark-enroll/src/policy.rs:30-43`](../../nonos-stark-enroll/src/policy.rs#L30-L43 "enroll_native")). The construction has no trusted setup and rests on hashing, Poseidon over the Goldilocks field and FRI for the low-degree test, which is why it is post-quantum by construction ([`stark-attest/README.md:11-14`](../../stark-attest/README.md#L11-L14 "Poseidon")). The tree, the leaf and the trailer layouts are on [STARK attestation](stark-attestation.md).

## Capsule enrolment: a Poseidon path, no proof

Each capsule is enrolled at its own slot of a 256-slot Poseidon tree and ships a v5 trailer, `NZKPATH2`: eight siblings and the slot, 266 bytes ([`nonos-attest-path/src/v5/path.rs:35`](../../nonos-attest-path/src/v5/path.rs#L35 "MAGIC_V5"), [STARK attestation](stark-attestation-trailers.md#the-v5-trailer)). No proof is checked, because every input of the statement is public ([`src/security/capsule_attest/path.rs:17-23`](../../src/security/capsule_attest/path.rs#L17-L23 "proof")): the gate builds the context from the ELF it is about to run, the capabilities it is about to grant and the epoch, and folds the path with `verify_v5` under the root of the kernel. Any other trailer is refused, and a v4 trailer is read only under `nonos-dev-attest` ([`src/security/capsule_attest/path.rs:65-84`](../../src/security/capsule_attest/path.rs#L65-L84 "check_against"), [`nonos-attest-path/src/v5/path.rs:80`](../../nonos-attest-path/src/v5/path.rs#L80 "verify_v5")).

Measured on 2026-12-11 at commit d9916be8ab, wall-clock on one 4-core machine: enrolling 170 capsules took 0.11 s against 101 s to prove them in format 8, and verifying all 170 took 0.06 s ([`stark-attestation.md:80`](stark-attestation-trailers.md#who-makes-the-trailers "enroll_native")).

## Key exchange

| Where | What | Status | Code |
|---|---|---|---|
| Shielded notes | each note is a 1,186-byte X-Wing blob: ML-KEM-768, then X25519, then ChaCha20-Poly1305 under a SHA3-256 key; it stays sealed while either holds, and there is no classical-only version on either pool | the format the pool carries; its transfer proof verifier is not yet built ([private transfers](private-transfers.md#private-nox-transfers-without-a-relayer "verifier")) | [`notes/README.md:12-20`](../../userland/shield_core/src/notes/README.md#L12-L20 "X-Wing"), [`notes/README.md:31-32`](../../userland/shield_core/src/notes/README.md#L31-L32 "ML-KEM-768") |
| The Mesh | two machines pair by an X-Wing exchange, then prove an eight-digit code under keys HKDF-SHA-512 derives from the secret | a library: no capsule uses it yet (MS-1 built, MS-5 open) | [`tide_mesh/src/lib.rs:20-23`](../../userland/tide_mesh/src/lib.rs#L20-L23 "X-Wing"), [`tide_mesh/src/keys.rs:17-22`](../../userland/tide_mesh/src/keys.rs#L17-L22 "HKDF"), [`tide_mesh/README.md:16`](../../userland/tide_mesh/README.md#L16 "capsule") |
| nsh/1 | the hellos are an X-Wing exchange, and a signed frame carries a `HybridSig`, Ed25519 then ML-DSA-65 | specification and library crates | [`nsh_crypto/src/kem.rs:17-21`](../../userland/nsh_crypto/src/kem.rs#L17-L21 "X-Wing"), [`nsh-v1-wire.md:23-24`](../nsh/nsh-v1-wire-encoding.md#encoding-rules "HybridSig") |
| The kernel | ML-KEM code is built only with `mlkem512`, `mlkem768` or `mlkem1024`; no boot profile turns one on, and the flake check builds `mldsa2,mlkem512`, `mldsa3,mlkem768` and `mldsa5,mlkem1024` only to prove they compile | not built | [`src/crypto/pqc/mod.rs:21-22`](../../src/crypto/pqc/mod.rs#L21-L22 "kyber"), [`Cargo.toml:1591-1596`](../../Cargo.toml#L1591-L1596 "mlkem768"), [`tools/nix/checks.nix:15`](../../tools/nix/checks.nix#L15 "kernelFeatureSets") |

The rows of the Mesh are in [`docs/release/0.9.4/ai.md:105`](../release/0.9.4/ai.md#the-mesh "MS-1") and [`ai.md:109`](../release/0.9.4/ai.md#the-mesh "MS-5"). `pqc-unvetted` guards SPHINCS+, NTRU and McEliece, not ML-KEM ([`src/crypto/pqc/mod.rs:26-33`](../../src/crypto/pqc/mod.rs#L26-L33 "unvetted")); [algorithms and tests](randomness-algorithms.md) says why those three are not shipped.

## Hashes

| Hash | What it measures, binds or pins | Code |
|---|---|---|
| BLAKE3 | the capsule measurement; the kernel signed message; key ids; the capability token MAC; the local-build tag | [`measured.rs:72-77`](../../src/security/capsule_attest/image/measured.rs#L72-L77 "blake3"), [`material.rs:59-60`](../../src/capabilities/token/material.rs#L59-L60 "new_keyed") |
| SHA-256 | the boot-root record digest; the PCR 4 replay; pinned TLS root keys | [`nonos-boot-measure/src/record/check.rs:24-29`](../../nonos-boot-measure/src/record/check.rs#L24-L29 "Sha256"), [`tls-and-certificates.md:130`](tls-and-certificates-chain.md#where-the-roots-come-from "is_trusted_spki_hash") |
| SHA3-256 | the view tag and seal key of a note | [`notes/README.md:18-20`](../../userland/shield_core/src/notes/README.md#L18-L20 "SHA3-256") |
| SHA-512 | the Mesh key schedule | [`tide_mesh/src/keys.rs:41-45`](../../userland/tide_mesh/src/keys.rs#L41-L45 "Sha512") |
| Poseidon, Goldilocks | the attestation trees of capsules, kernel and loader | [`nonos-attest-path/src/v5/path.rs:29-31`](../../nonos-attest-path/src/v5/path.rs#L29-L31 "Poseidon") |
| Poseidon2 | the note tree of the shielded pool | [`notes.md:6`](private-transfers/notes.md#private-transfers-notes-nullifiers-and-the-tree "Poseidon2") |

## Limits

Each classical link, and what a quantum attacker gains against it, is on [What is still classical](post-quantum-limits.md), with the open rows and the comments that no longer match the code.

## Check it yourself

```sh
grep -n "NONOS_PRODUCTION_POLICY" src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs
bash nonos-ci/check-pqclean-pin.sh
bash nonos-ci/check-pqc-unvetted.sh
(cd userland/tide_mesh && cargo test)
```

On 2026-12-20 the pin check printed `ok pqclean tree hash matches pin (0fd27931b0d2587e95c0715c2d9065a07dcc7304)`, and `check-pqc-unvetted.sh` printed nothing and exited 0. The Mesh tests need crates the sandbox could not fetch, and were not run for this page.
