# policy_proofs libc_shim

A host stand-in for `nonos_libc`, built under the library name `nonos_libc` so the policy service files that [`policy_proofs`](../README.md) mounts resolve their `use` lines unchanged ([`Cargo.toml:18`](../Cargo.toml#L18 "policy_proofs_libc_shim")). It answers the kernel calls the policy service makes while it handles a frame, as the kernel would, and keeps what it saw for the test to read.

| Call | Answer |
|---|---|
| [`mk_ipc_reply`](src/lib.rs#L66 "mk_ipc_reply") | kept, read back with [`take_replies`](src/lib.rs#L52 "take_replies") |
| [`mk_service_lookup`](src/lib.rs#L72 "mk_service_lookup") | knows one trusted setter, `app.settings`, at [`SETTER_PID`](src/lib.rs#L32 "SETTER_PID") 41 |
| [`userland/policy_proofs/libc_shim/src/lib.rs:122`](src/lib.rs#L122 "mk_ipc_call_timeout") | answered by whatever the test installs with [`userland/policy_proofs/libc_shim/src/lib.rs:112`](src/lib.rs#L112 "answer_calls") |
| [`userland/policy_proofs/libc_shim/src/lib.rs:157`](src/lib.rs#L157 "mk_admin_policy_push") | accepted |
| [`mk_debug`](src/lib.rs#L45 "mk_debug") | kept, read back with `take_said` |

[`safe_forms.rs`](src/safe_forms.rs#L20 "ipc_reply") gives the safe wrappers of the real libc on top of these raw calls. Pointers become memory here, under the contract of the real ABI: a pointer names `len` live bytes of the caller for the duration of the call ([`lib.rs:24`](src/lib.rs#L24 "pointers")).

It has no tests of its own; `cargo test` in this directory builds it and runs 0 (2026-12-14). No capsule and no image links it.
