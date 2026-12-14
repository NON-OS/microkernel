# anon_tls12_proofs shim

A host stand-in for the `nonos_libc` calls the TLS 1.2 module of `net.anon` makes, answered by RustCrypto and written apart from the capsule ([`Cargo.toml:4`](Cargo.toml#L4 "RustCrypto")). [`anon_tls12_proofs`](../README.md) takes it under the name `nonos_libc` ([`../Cargo.toml:20`](../Cargo.toml#L20 "anon_tls12_proofs_shim")).

It exists so a handshake replays byte for byte: randomness is a seeded per-thread generator (`seed`), and `advance` moves the clock so a replay that has run dry reaches its deadline without waiting ([`src/lib.rs:34`](src/lib.rs#L34 "seed"), [`src/lib.rs:40`](src/lib.rs#L40 "advance")). SHA-256, HMAC, and AEAD encrypt and decrypt with AES-GCM or ChaCha20-Poly1305 are computed here ([`src/lib.rs:139`](src/lib.rs#L139 "crypto_encrypt_aad")).

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | clock, seeded random, hash, HMAC, AEAD |
| [`src/safe_forms.rs`](src/safe_forms.rs) | the safe wrappers under the names libc gives them |

The `nonos_tls` names the module takes are in the sibling [`tls_shim`](../tls_shim/README.md).

## Limits

HKDF is not used by the TLS 1.2 path and is not implemented here ([`src/lib.rs:107`](src/lib.rs#L107 "crypto_hkdf_sha256")). No socket exists; the tests supply the peer bytes.
