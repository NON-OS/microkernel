# tls_proofs_shim

The `nonos_libc` that `nonos_tls` builds against when `tls_proofs` runs it on the host. Crypto syscalls are framed as the kernel frames them and served by the real request dispatch of the crypto capsule, mounted by path; each call is counted per thread so a test can say how many pool round trips a handshake step costs.

Only [`tls_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:22`](../Cargo.toml#L22 "tls_proofs_shim")). The real `nonos_userland_libc` forwards crypto calls through the kernel to the crypto pool capsule; neither exists on the host.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_userland_libc") | Crate root; mounts the crypto capsule protocol and re-exports the calls |
| [`aead.rs`](src/aead.rs#L17 "syscalls") | The AEAD syscalls, ChaCha20-Poly1305 only, as the record layer uses them |
| [`crypto.rs`](src/crypto.rs#L17 "syscalls"), [`count.rs`](src/count.rs#L17 "threads") | Random, X25519, SHA-256 hash and HMAC forwarded to the pool; per-thread call counts |
| [`ipc.rs`](src/ipc.rs#L17 "finding") | `mk_service_lookup` and `mk_ipc_call` to the stand-in pool on port 4102 |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe libc wrappers over the raw calls above |
| [`serve.rs`](src/serve.rs#L17 "dispatch"), [`server.rs`](src/server.rs#L17 "capsule") | One request in the v1 kernel frame, run through the capsule request side mounted from its own source |
| [`silent.rs`](src/silent.rs#L17 "request") | A pool that never answers, so a call times out on the shim clock as on the kernel |
| [`time.rs`](src/time.rs#L17 "yielding") | RTC, uptime and millisecond clocks with a per-thread skip, and `mk_yield` |

Some code is not faked but mounted from the shipping tree with `#[path]`, so the driver under test reaches it through the code it ships with: `userland/capsule_crypto/src/protocol/mod.rs` ([`lib.rs:25`](src/lib.rs#L25 "protocol")); `userland/capsule_crypto/src/server/dispatch.rs` ([`server.rs:19`](src/server.rs#L19 "dispatch")); `userland/capsule_crypto/src/server/handlers/mod.rs` ([`server.rs:21`](src/server.rs#L21 "handlers")); `userland/capsule_crypto/src/server/wipe.rs` ([`server.rs:23`](src/server.rs#L23 "wipe")).

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.
