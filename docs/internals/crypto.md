# crypto

`src/crypto/` is the primitive library of the kernel: hashes, AEADs, classical signatures, post-quantum schemes, key derivation and the RNG ([`src/crypto/mod.rs:17`](../../src/crypto/mod.rs#L17 "crypto")). It guarantees that a boot is seeded only from a source a device vouches for (the CPU random instruction, the firmware seed the loader vouched for, or the TPM) and never from timer jitter alone, and that the four primitives the kernel signs and seals with are checked against published answers on the running machine before any capsule signature is verified.

Classical primitives are in-tree Rust. ML-DSA-65 and ML-KEM are PQClean C, compiled by `build.rs` and called through FFI ([`build.rs:199`](../../build.rs#L199 "compile_pqclean_mldsa")). There is no STARK, FRI or Poseidon code under `src/crypto/`. Capsule admission on a release image folds a v5 Poseidon path in [security](security.md) (`src/security/capsule_attest/path.rs`); the STARK provers and verifiers live in the top-level crates `stark-attest/`, `nonos-stark-enroll/` and `nonos-shield-prove/`.

## Seeding the RNG

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    cpu["RDSEED or RDRAND"] -->|first choice| decide["boot_rule::decide"]
    fw["EFI_RNG seed vouched by loader"] -->|no CPU source| decide
    tpm["TPM2_GetRandom"] -->|neither above| decide
    decide -->|no source| halt["refuse to boot"]
    decide -->|seeded| rng["GLOBAL_RNG ChaCha"]
    seed["loader rng.seed32"] -->|apply_boot_seed| rng
    capsule["entropy capsule bytes"] -->|mixed later, never alone| rng
    rng -->|fill_random_bytes_secure| users["keys, nonces, IPC MAC"]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class cpu,fw,tpm,seed trusted
    class decide,rng,users ring0
    class capsule ring3
    class halt refused
```

## The RNG and its failure paths

`decide` is the pure seeding rule: CPU, else firmware, else TPM, asked only when the two before it are missing ([`src/crypto/util/rng/entropy/boot_rule.rs:34`](../../src/crypto/util/rng/entropy/boot_rule.rs#L34 "decide")). The platform baseline enforces it: with no source the boot prints `[FATAL] entropy` and halts ([`src/kernel_core/init/platform/entropy.rs:27`](../../src/kernel_core/init/platform/entropy.rs#L27 "init_entropy")). `init_rng` seeds a ChaCha generator under the `GLOBAL_RNG` lock and wipes the seed; a failed collection leaves the state uninitialized and returns the error ([`src/crypto/util/rng/global/init.rs:39`](../../src/crypto/util/rng/global/init.rs#L39 "init_rng"), [`src/crypto/util/rng/global/state.rs:33`](../../src/crypto/util/rng/global/state.rs#L33 "GLOBAL_RNG")), and `init_core_services` stops the boot on that error.

Each draw comes in two forms. The plain form never fails ([`src/crypto/util/rng/global/generate.rs:55-64`](../../src/crypto/util/rng/global/generate.rs#L55-L64 "fill_random_bytes")):

```rust
pub fn fill_random_bytes(buf: &mut [u8]) {
    if ensure_initialized().is_ok() {
        if let Some(ref mut rng) = *GLOBAL_RNG.lock() {
            super::reseed::draw(rng, buf);
            return;
        }
    }

    fill_with_fallback_secure(buf);
}
```

When the seeded generator cannot answer it falls back to the hardware source, and failing that to the time counter mixed with a count, which is weak; serial says once a boot which source line drew before seeding and when a weak value was handed out ([`src/crypto/util/rng/global/fallback.rs:19`](../../src/crypto/util/rng/global/fallback.rs#L19 "weak")). The `_secure` form returns an error instead ([`src/crypto/util/rng/global/generate.rs:66`](../../src/crypto/util/rng/global/generate.rs#L66 "fill_random_bytes_secure")); cryptoblock sector nonces use it ([`src/fs/cryptoblock/seal.rs:24`](../../src/fs/cryptoblock/seal.rs#L24 "fill_random_bytes_secure")).

## The power-on self-test

`run_selftest` runs four known-answer tests: SHA3-256, BLAKE3, ChaCha20-Poly1305 and Ed25519. Round-trip checks are left out because they report nothing a self-test can act on ([`src/crypto/application/certification/selftest.rs:35`](../../src/crypto/application/certification/selftest.rs#L35 "CHECKS")). It returns false and logs `[CRYPTO-POST] FAIL <name>` on a mismatch; [kernel_core](kernel-core.md) discards the result, so a failure does not stop the boot.

## Post-quantum scope

ML-DSA-65 is always built; ML-KEM only with an `mlkem512`, `mlkem768` or `mlkem1024` feature; SPHINCS+, NTRU and Classic McEliece only under `pqc-unvetted`, and otherwise each call is refused by name with "algorithm not shipped" ([`src/crypto/pqc/mod.rs:22`](../../src/crypto/pqc/mod.rs#L22 "kyber"), [`src/crypto/pqc/unvetted_off.rs:17`](../../src/crypto/pqc/unvetted_off.rs#L17 "SPHINCS")).

## Interfaces

| Item | Where | What it does |
|---|---|---|
| `sign`, `verify` (Ed25519) | [`asymmetric/ed25519/signature.rs:92`](../../src/crypto/asymmetric/ed25519/signature.rs#L92 "sign") | Classical signatures; `KeyPair` at `:32`. |
| `ml_dsa_65_verify` | [`pqc/ml_dsa_65/api.rs:28`](../../src/crypto/pqc/ml_dsa_65/api.rs#L28 "ml_dsa_65_verify") | ML-DSA-65 verify over FFI. |
| `ml_dsa_65_sign` | [`pqc/ml_dsa_65/drawn.rs:42`](../../src/crypto/pqc/ml_dsa_65/drawn.rs#L42 "ml_dsa_65_sign") | ML-DSA-65 sign. |
| `Aead`, `Chacha20Poly1305Aead` | [`core/aead.rs:46`](../../src/crypto/core/aead.rs#L46 "Chacha20Poly1305Aead") | Seal and open with a 96-bit nonce; the key is zeroed on drop. |
| `argon2id` | [`util/argon2/mod.rs:21`](../../src/crypto/util/argon2/mod.rs#L21 "argon2id") | Passphrase KDF. |
| `get_random_bytes` | [`mod.rs:59`](../../src/crypto/mod.rs#L59 "get_random_bytes") | The re-exported RNG surface. |

Paths in the table are under `src/crypto/`. Outside itself the module calls only `arch`, `sys`, `time`, `interrupts` and `boot` (`grep -rhoE 'crate::[a-z_]+' src/crypto`); it never calls [security](security.md), [fs](fs.md) or [elf](elf.md).

## Limits

- A failed self-test is logged, not enforced.
- The plain RNG forms can hand out a weak value before seeding; the boot log names the caller.
- The PQClean archives are third-party C and are not checked by the self-test.

## Check it yourself

```sh
cargo test --manifest-path userland/crypto_proofs/Cargo.toml
grep -rli 'stark\|poseidon' src/crypto
```

See also: [Randomness and cryptography](../security/randomness-and-cryptography.md), [STARK attestation](../security/stark-attestation.md), [fs](fs.md).
