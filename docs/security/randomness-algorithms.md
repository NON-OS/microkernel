# Randomness and cryptography: algorithms and tests

Part of [Randomness and cryptography](randomness-and-cryptography.md).

## Which algorithm is used where

| Algorithm | Used for | Code |
|---|---|---|
| Ed25519 and ML-DSA-65 | every [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate) and capsule [manifest](../overview/glossary-linux-personality.md#manifest) at spawn, both required | `NONOS_PRODUCTION_POLICY`, [`src/security/nonos_id_cert/policy.rs:28-29`](../../src/security/nonos_id_cert/policy.rs#L28-L29 "NONOS_PRODUCTION_POLICY") |
| Ed25519 | the kernel in-tree verifier | `verify`, [`src/crypto/asymmetric/alg_id/verify.rs:27-34`](../../src/crypto/asymmetric/alg_id/verify.rs#L27-L34 "verify") |
| ML-DSA-65 | PQClean C code called through FFI; ML-DSA-44 and ML-DSA-87 ids are refused | `MlDsa44`, [`src/crypto/asymmetric/alg_id/verify.rs:45-46`](../../src/crypto/asymmetric/alg_id/verify.rs#L45-L46 "MlDsa44") |
| BLAKE3 | the capability token MAC, one keyed hash read to 64 bytes | `mac64`, [`src/capabilities/token/material.rs:59-65`](../../src/capabilities/token/material.rs#L59-L65 "mac64") |
| SHA-256 | the seed hash of the kernel generator | `sha256`, [`src/crypto/util/rng/entropy/collect/pool.rs:75`](../../src/crypto/util/rng/entropy/collect/pool.rs#L75 "sha256") |
| ChaCha20 | both generators | `chacha20_block`, [`src/security/entropy_capsule/fast.rs:65`](../../src/security/entropy_capsule/fast.rs#L65 "chacha20_block"); `ChaChaRng`, [`src/crypto/util/rng/csprng.rs:25`](../../src/crypto/util/rng/csprng.rs#L25 "ChaChaRng") |
| ChaCha20-Poly1305 | each sector of the [data volume](../overview/glossary-claim-epoch.md#data-volume) | `aead_encrypt`, [`src/fs/cryptoblock/seal.rs:46-47`](../../src/fs/cryptoblock/seal.rs#L46-L47 "aead_encrypt") |
| Keccak-256 | `CryptoKeccak256` | `keccak256`, [`src/crypto/symmetric/chacha20poly1305/aead.rs:26`](../../src/crypto/symmetric/chacha20poly1305/aead.rs#L26 "aead_encrypt") |
| hashes, AEAD, X25519, HMAC, HKDF for capsules | `crypto_pool` | `dispatch`, [`userland/capsule_crypto/src/server/dispatch.rs:28-50`](../../userland/capsule_crypto/src/server/dispatch.rs#L28-L50 "dispatch") |
| P-256, P-384, RSA | certificate checks in TLS, through `crypto_pool` | `crypto_status`, `userland/nonos_tls/src/verify_p256.rs:22` |

The loader own Ed25519 and ML-DSA-65 checks of the kernel are on [Boot chain and signatures](boot-chain-and-signatures.md). ML-DSA-65 verification runs on a dedicated 256 KiB stack on x86_64 (`VERIFY_STACK_SIZE`, [`src/crypto/pqc/ml_dsa_65/verify_stack/dedicated.rs:26`](../../src/crypto/pqc/ml_dsa_65/verify_stack/dedicated.rs#L26 "VERIFY_STACK_SIZE")). The kernel also carries in-tree P-256, P-384, RSA, AES-GCM and Curve25519 code under `src/crypto/asymmetric` and `src/crypto/symmetric`; the capsule checks above use the crates instead.

## Post-quantum code in the kernel

`src/crypto/pqc` holds five algorithm modules and `quantum`, a dispatch layer over them, and only `kyber` is behind a feature ([`src/crypto/pqc/mod.rs:22-33`](../../src/crypto/pqc/mod.rs#L22-L33 "kyber")).

| Module | In a release kernel | Origin | Row in `verification/ASSUMPTIONS.md` |
|---|---|---|---|
| `ml_dsa_65` | built, and called for every signature check | PQClean `crypto_sign/ml-dsa-65/clean` | `prim:crypto/pqc/ml_dsa_65` |
| `kyber`, ML-KEM | not built; its C is compiled | PQClean `crypto_kem/ml-kem-768/clean` | `prim:crypto/pqc/kyber` |
| `sphincs`, SPHINCS+-128s-simple | not shipped: built only with `pqc-unvetted` | in-tree Rust | `prim:crypto/pqc/sphincs` |
| `ntru`, NTRU-HPS-4096-821 | not shipped: built only with `pqc-unvetted` | in-tree Rust | `prim:crypto/pqc/ntru` |
| `mceliece`, McEliece348864 | not shipped: built only with `pqc-unvetted` | in-tree Rust | `prim:crypto/pqc/mceliece` |

`kyber` needs `mlkem512`, `mlkem768` or `mlkem1024`, and no [build profile](../overview/glossary-boot-root-record.md#build-profile) turns one on ([`src/crypto/pqc/mod.rs:21-22`](../../src/crypto/pqc/mod.rs#L21-L22 "mlkem1024"), [`Cargo.toml:1575-1580`](../../Cargo.toml#L1575-L1580 "mlkem768") with `mlkem768`). `build.rs` still compiles the PQClean ML-KEM-768 C files into every kernel build, with no Rust code calling them unless a feature is on (`compile_pqclean_mlkem`, [`build.rs:118-130`](../../build.rs#L118-L130 "compile_pqclean_mlkem")). It compiles ML-DSA-65 the same way unless `mldsa2` or `mldsa5` picks ML-DSA-44 or ML-DSA-87 (`compile_pqclean_mldsa`, [`build.rs:199-211`](../../build.rs#L199-L211 "compile_pqclean_mldsa")). The three in-tree modules are called only by the dispatch layer `quantum`, by `src/security/quantum`, whose key operations nothing outside it calls, and, for SPHINCS+ and NTRU, by the round trips `kat_sphincs` and `kat_ntru` (`src/crypto/application/certification/unvetted/`, built only with `pqc-unvetted`). Nothing calls those two, and the boot self-test leaves them out of `CHECKS` on purpose ([`src/crypto/application/certification/selftest.rs:35-38`](../../src/crypto/application/certification/selftest.rs#L35-L38 "CHECKS")). None of the three is reached by a system call or a capsule in this release.

**SPHINCS+, NTRU and McEliece are not shipped.** Each of the three in-tree implementations fails its first full run:

- The key generation of NTRU never ends. Each secret has as many +1 as -1 coefficients, so it is zero at x = 1 and has no inverse modulo x^N - 1, and the loop draws again forever.
- SPHINCS+ signing shifts the 32-bit leaf index by up to 54 bits (`src/crypto/pqc/sphincs/sign.rs`): a debug build panics from the fourth layer, and a release build wraps to a wrong index.
- The key generation of McEliece indexes the degree of a zero polynomial, `usize::MAX`, in `polynomial_gcd` (`src/crypto/pqc/mceliece/goppa/poly.rs`), and panics.

All three, their wrappers and their round trips are built only under the `pqc-unvetted` feature (`src/crypto/pqc/mod.rs`, `src/crypto/pqc/unvetted/`). Without it, each wrapper that `src/security/quantum` calls refuses with "algorithm not shipped" (`src/crypto/pqc/unvetted_off.rs`). `nonos-ci/check-pqc-unvetted.sh`, run by the static checks, refuses any default, profile, build target or CI file that turns the feature on. Each stays out until it passes its published vectors. The kernel post-quantum algorithms are ML-KEM-768 and ML-DSA-65, from the pinned PQClean sources.

PQClean is vendored in `third_party/pqclean`, and [PROVENANCE.md](../../third_party/pqclean/PROVENANCE.md) records why and from where: upstream commit `3730b32aa50b`, every vendored file byte-identical to it and the upstream `test/` left out, with the compiled directories also identical to the last upstream commit `0586a824fc0d`. `build.rs` compiles one of the three ML-KEM sizes per build. `nonos-ci/check-pqclean-pin.sh` checks that `PROVENANCE.md` declares the pin, then hashes the committed listing of that directory, each file with its object id and `PROVENANCE.md` left out, and compares the hash with `EXPECTED` ([`nonos-ci/check-pqclean-pin.sh:21-49`](../../nonos-ci/check-pqclean-pin.sh#L21-L49 "EXPECTED")). `nonos-ci/run-static-checks.sh` runs it. The pin was stale at the 0.9.3.5 tag (NKA-2026-017) and now holds:

```sh
bash nonos-ci/check-pqclean-pin.sh
```

```text
ok pqclean tree hash matches pin (0fd27931b0d2587e95c0715c2d9065a07dcc7304)
```

## What rests on trust

[verification/ASSUMPTIONS.md](../../verification/ASSUMPTIONS.md) lists what the security claims rest on without proof. The rows for this page are `hw:rdrand`, that RDRAND and RDSEED return unpredictable values, `stated:hash-collision` for BLAKE3, SHA-2 and SHA-3, `crate:blake3` and `crate:sha2` for the hashing crates linked into ring 0, `hw:tpm`, and one `prim:` row for each in-tree primitive, every one marked unproven. PQClean is named only in the two ML-KEM rows, `prim:crypto/pqc/kyber_ffi` and `prim:crypto/pqc/kyber_drawn`; for ML-DSA, `prim:crypto/pqc/ml_dsa_65` covers the module that calls its C code. There is no row for the two generators, and none for the crates `crypto_pool` links, since the crate rows cover only what is linked into ring 0 and into the loader. `python3 tools/nonos-assumptions` checks the register against the tree and reported `367 found, 12 stated, 0 unlisted, 0 stale` on 2026-12-20.

## Host tests

Each [proof crate](../overview/glossary-peer-list.md#proof-crate) below passed host `cargo test` on 2026-12-21; for `nonos-sign` that is the test set the flake check runs.

| Crate | What it covers | Tests |
|---|---|---|
| `crypto_proofs` | the SHA-256 of the kernel, SHA-512, SHA-3, BLAKE3, HMAC, HKDF, ChaCha20-Poly1305, AES-128-GCM, Ed25519, P-256, P-384 and RSA PKCS#1 v1.5 code, mounted by `#[path]` and run against RFC, NIST and BLAKE3 team vectors, RSA against a signature made with OpenSSL | 96 |
| `capsule_crypto_proofs` | `crypto_pool` RSA scheme choice, including SHA-1 and a real Tor directory authority certificate (those of gabelmoo) | 19 |
| `nonos-sign` | the host signer, built from the same PQClean ML-DSA-65 sources, with a hybrid sign and verify round trip | 40 |
| `service_header_proofs` | the request header decode of `entropy_pool` and seven other services | 16 |
| `virtio_rng_proofs` | the virtio-rng driver capsule queue and registers | 38 |

The `kernel-features-*` checks type-check the kernel with `mldsa3,mlkem768`, `mldsa2,mlkem512` and `mldsa5,mlkem1024` (`kernelFeatureSets`, [`tools/nix/checks.nix:15`](../../tools/nix/checks.nix#L15 "kernelFeatureSets")), and they passed too. No host test covers the two generators, the entropy capsule sources, the kernel ML-DSA-65 wrapper or the in-tree SPHINCS+, NTRU and McEliece code.

At boot, `run_selftest` checks SHA3-256, BLAKE3, ChaCha20-Poly1305 and Ed25519 against published answers on the machine itself (`CHECKS`, [`src/crypto/application/certification/selftest.rs:35-40`](../../src/crypto/application/certification/selftest.rs#L35-L40 "CHECKS")). A failure is printed as `[CRYPTO-POST] FAIL` with the name, and the boot continues (`run_selftest`, [`src/kernel_core/init/entry/microkernel_init.rs:58`](../../src/kernel_core/init/entry/microkernel_init.rs#L58 "run_selftest")). [Tests and proofs](../contributing/tests-and-proofs.md) explains how to run the proof crates.
