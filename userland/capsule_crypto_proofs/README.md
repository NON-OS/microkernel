# capsule_crypto_proofs

Host tests for the crypto pool `capsule_crypto`: its RSA scheme selection, and the handlers that hold keys and plaintext [`userland/capsule_crypto_proofs/src/lib.rs:17`](src/lib.rs#L17 "//! Host proofs for the crypto pool"). Each module under test is the file the capsule compiles, mounted by `#[path]`. The RSA vector is a directory authority certificate the network served, and the signature checked is the one it arrived with [`userland/capsule_crypto_proofs/Cargo.toml:9-11`](Cargo.toml#L9-L11 "Its signature is not").

## What it mounts

| Shipping source | Mounted at |
|---|---|
| `capsule_crypto/src/server/handlers/rsa_scheme.rs`: `digest_len` and `verify` | [`userland/capsule_crypto_proofs/src/lib.rs:26`](src/lib.rs#L26 "rsa_scheme.rs") |
| `capsule_crypto/src/protocol/mod.rs`: the request frame and op numbers | [`userland/capsule_crypto_proofs/src/lib.rs:32`](src/lib.rs#L32 "protocol/mod.rs") |
| `capsule_crypto/src/server/wipe.rs` | [`userland/capsule_crypto_proofs/src/server/mod.rs:20`](src/server/mod.rs#L20 "wipe.rs") |
| The AEAD frame, AES-256-GCM and ChaCha20-Poly1305 seal and open, HKDF-SHA256, HMAC-SHA256 and X25519 handlers | [`userland/capsule_crypto_proofs/src/server/handlers/mod.rs:19-37`](src/server/handlers/mod.rs#L19-L37 "aead_frame/mod.rs") |

The dependencies are the crates and versions `capsule_crypto` takes: `rsa` 0.10, `sha2` 0.10, `sha1` 0.11 and the handler crates [`userland/capsule_crypto_proofs/Cargo.toml:24-33`](Cargo.toml#L24-L33 "rsa = "), as in [`userland/capsule_crypto/Cargo.toml:25-36`](../capsule_crypto/Cargo.toml#L25-L36 "sha1   ="). `base64ct` is the one addition; only the PEM helper of the tests uses it [`userland/capsule_crypto_proofs/src/cert/pem.rs:22`](src/cert/pem.rs#L22 "use base64ct").

## The RSA schemes

`digest_len(scheme, hashid)` gives 32, 48 or 64 bytes for `hashid` 0, 1 and 2, and 20 bytes for `hashid` 3 (SHA-1) only under schemes 0 and 2 [`userland/capsule_crypto/src/server/handlers/rsa_scheme.rs:35-38`](../capsule_crypto/src/server/handlers/rsa_scheme.rs#L35-L38 "0 => Some(32)"). `verify` maps scheme 0 to PKCS#1 v1.5 with a DigestInfo prefix, scheme 1 to PSS at SHA-256, -384 and -512, and scheme 2 to PKCS#1 v1.5 over a bare digest; any other pair is refused [`userland/capsule_crypto/src/server/handlers/rsa_scheme.rs:60-68`](../capsule_crypto/src/server/handlers/rsa_scheme.rs#L60-L68 "(0, 0) =>").

## Vectors

| Vector | Source, as the code states it |
|---|---|
| `vectors/tor-authority-cert.txt` | the certificate of the Tor directory authority gabelmoo, fetched from 131.188.40.189:80 on 2026-11-27 [`userland/capsule_crypto_proofs/Cargo.toml:8-9`](Cargo.toml#L8-L9 "The vector is a real directory authority certificate"), loaded by [`userland/capsule_crypto_proofs/src/cert/parse.rs:29`](src/cert/parse.rs#L29 "pub const CERT") |
| `src/tests/sha1_vector.rs` | a SHA-1 PKCS#1 v1.5 signature with its DigestInfo, the shape an Alpine index is signed in, made by `openssl dgst -sha1 -sign` with a throwaway key [`userland/capsule_crypto_proofs/src/tests/sha1_vector.rs:18-19`](src/tests/sha1_vector.rs#L18-L19 "//! A SHA-1 PKCS#1 v1.5 signature") |
| HKDF, HMAC, X25519 answers | RFC 5869, RFC 4231 and RFC 7748 [`userland/capsule_crypto_proofs/src/handler_tests.rs:19`](src/handler_tests.rs#L19 "(RFC 5869, RFC 4231 and RFC 7748") |
| AEAD ciphertexts | sealed by pyca/cryptography under key 0..32, nonce 0..12 and aad `head` [`userland/capsule_crypto_proofs/src/handler_tests.rs:125`](src/handler_tests.rs#L125 "sealed by pyca/cryptography") |

The helpers in `src/cert/` find the signed span, the identity key and the signature of the certificate [`userland/capsule_crypto_proofs/src/cert/parse.rs:17`](src/cert/parse.rs#L17 "//! The signed span"), and `src/spki.rs` wraps a PKCS#1 key into the SubjectPublicKeyInfo the pool takes [`userland/capsule_crypto_proofs/src/spki.rs:17`](src/spki.rs#L17 "//! Wrapping a PKCS#1 RSAPublicKey").

## What the tests hold

| Property | Test |
|---|---|
| The identity key of the vector hashes, as PKCS#1 DER under SHA-1, to the v3 identity `capsule_net_anon` lists for gabelmoo ([`userland/capsule_net_anon/src/directory/authority/list.rs:63`](../capsule_net_anon/src/directory/authority/list.rs#L63 "ED03BB616EB2F60BEC80151114BB25CEF515B226")) | [`userland/capsule_crypto_proofs/src/tests/anchor_tests.rs:45`](src/tests/anchor_tests.rs#L45 "fn the_identity_key_hashes_to_the_hardcoded_v3_identity") |
| The certificate signature verifies under scheme 2, is refused by the prefixed schemes, and a tampered digest is refused | [`userland/capsule_crypto_proofs/src/tests/unprefixed_tests.rs:24-48`](src/tests/unprefixed_tests.rs#L24-L48 "fn a_real_authority_certificate_verifies_under_scheme_two") |
| The SHA-1 DigestInfo signature verifies under scheme 0, tampering is refused, it is not an unprefixed one, and PSS is never offered at SHA-1 | [`userland/capsule_crypto_proofs/src/tests/sha1_prefixed_tests.rs:25-49`](src/tests/sha1_prefixed_tests.rs#L25-L49 "fn a_prefixed_sha1_signature_verifies_under_scheme_zero") |
| Adding scheme 2 widened nothing: lengths per scheme, 20 bytes under the PKCS#1 schemes only, unknown schemes refused, a bare PKCS#1 key refused as an argument | [`userland/capsule_crypto_proofs/src/tests/scheme_tests.rs:26-58`](src/tests/scheme_tests.rs#L26-L58 "fn the_prefixed_and_pss_schemes_keep_their_lengths") |
| HKDF gives RFC 5869 and every output length up to two blocks | [`userland/capsule_crypto_proofs/src/handler_tests.rs:60`](src/handler_tests.rs#L60 "fn hkdf_gives_rfc_5869_and_every_length_up_to_two_blocks") |
| HMAC gives RFC 4231 for a short and an over-long key | [`userland/capsule_crypto_proofs/src/handler_tests.rs:82`](src/handler_tests.rs#L82 "fn hmac_gives_rfc_4231_for_a_short_and_an_over_long_key") |
| X25519 gives RFC 7748 and refuses an all-zero shared secret | [`userland/capsule_crypto_proofs/src/handler_tests.rs:104`](src/handler_tests.rs#L104 "fn x25519_handlers_give_rfc_7748_and_refuse_a_zero_secret") |
| Both AEADs open what the independent seal made and refuse a flipped bit | [`userland/capsule_crypto_proofs/src/handler_tests.rs:132`](src/handler_tests.rs#L132 "fn both_aeads_open_what_an_independent_seal_made") |
| Both AEADs seal as the independent seal does and refuse an all-zero nonce | [`userland/capsule_crypto_proofs/src/handler_tests.rs:161`](src/handler_tests.rs#L161 "fn both_aeads_seal_as_an_independent_seal_does") |
| The wipe zeroes every byte, and the HKDF tail is zero before truncation | [`userland/capsule_crypto_proofs/src/handler_tests.rs:187`](src/handler_tests.rs#L187 "fn wipe_zeroes_every_byte") |

## Run it

```sh
cd userland/capsule_crypto_proofs && cargo test --release
nix build .#checks.x86_64-linux.proofs-capsule_crypto_proofs -L
```

`nix flake check` runs it as `proofs-capsule_crypto_proofs`: every `userland/*_proofs` crate with a `Cargo.lock` is a proof lane [`tools/nix/checks.nix:22-24`](../../tools/nix/checks.nix#L22-L24 "proofDirs ="). The lane runs `cargo test --release` with overflow checks on and one test thread [`tools/nix/checks.nix:145-149`](../../tools/nix/checks.nix#L145-L149 "export RUST_TEST_THREADS=1"), then clippy with `-D warnings` over all targets [`tools/nix/checks.nix:110`](../../tools/nix/checks.nix#L110 "cargo clippy --frozen --release --all-targets"). See [the flake checks page](../../docs/build/nix-flake-checks.md).

## Not covered

The IPC loop of the pool and the handlers not listed in `src/server/handlers/mod.rs` are not mounted. The SHA-256, -384 and -512 and PSS paths of `verify` are not run against third-party signatures here.
