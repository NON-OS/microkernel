# anon_tls12_proofs tls_shim

A host stand-in for the two names the TLS 1.2 module of `net.anon` takes from `nonos_tls`: the `Io` trait and the RSA verify of the crypto pool ([`Cargo.toml:3`](Cargo.toml#L3 "Io")). [`anon_tls12_proofs`](../README.md) takes it under the name `nonos_tls` ([`../Cargo.toml:21`](../Cargo.toml#L21 "tls_shim")).

The verify is the `rsa` crate, so the signature check in the proofs is not the code of the capsule checking itself ([`Cargo.toml:5`](Cargo.toml#L5 "signature")). Scheme 0 is PKCS#1 v1.5 and 1 is PSS with a salt the length of the hash; hash 0 is SHA-256 and 1 is SHA-384; any other pair returns false ([`src/lib.rs:37`](src/lib.rs#L37 "verify_rsa")).

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `SessionError`, `Io`, `verify_rsa` |

## Limits

The client offers RSA signature schemes only (PSS and PKCS#1 v1.5), so no other verify is stood in for ([`constants.rs:54`](../../capsule_net_anon/src/link/tls12/constants.rs#L54 "SIG_RSA_PSS_SHA256")).
