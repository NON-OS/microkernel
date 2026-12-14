# anon_onion_proofs shim

A host stand-in for `nonos_libc`, as the onion code of `net.anon` calls it. [`anon_onion_proofs`](../README.md) takes it under the name `nonos_libc` ([`../Cargo.toml:19`](../Cargo.toml#L19 "anon_onion_proofs_shim")).

It exists so an onion run is the same every time. The clock and the random source are per thread and set by the test (`set_ms`, `seed`), and every trace line is kept for `take_log` ([`src/lib.rs:20`](src/lib.rs#L20 "thread"), [`src/lib.rs:50`](src/lib.rs#L50 "take_log")). X25519, SHA-256, HMAC and HKDF are computed in place with RustCrypto and `x25519-dalek`, as the crypto pool would ([`src/lib.rs:109`](src/lib.rs#L109 "crypto_x25519_public"), [`src/lib.rs:133`](src/lib.rs#L133 "crypto_hkdf_sha256")).

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | clock, seeded random, trace log, crypto calls, IPC calls that reach nothing |
| [`src/safe_forms.rs`](src/safe_forms.rs) | the safe wrappers under the names libc gives them |

## Limits

IPC reaches nothing: `net.tcp` and the RSA verify of the pool are not on the onion path, so those calls return without effect ([`src/lib.rs:23`](src/lib.rs#L23 "IPC"), [`src/lib.rs:144`](src/lib.rs#L144 "mk_ipc_call")). The crypto here is a reference implementation, not the crypto pool capsule itself.
