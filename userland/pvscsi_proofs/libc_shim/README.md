# pvscsi_proofs libc_shim

A host stand-in for `nonos_libc`, named `nonos_libc` so the PVSCSI driver and serve files that [`pvscsi_proofs`](../README.md) mounts build unchanged ([`Cargo.toml:19`](../Cargo.toml#L19 "pvscsi_proofs_libc_shim")). Everything it records is per thread, and every test runs on its own thread ([`lib.rs:17`](src/lib.rs#L17 "nonos_libc")).

| Module | Stands in for |
|---|---|
| [`devices.rs`](src/devices.rs#L53 "set_devices") | the broker device list, as a test sets it |
| [`ipc.rs`](src/ipc.rs#L29 "mk_ipc_send") | sends, kept for [`sent`](src/ipc.rs#L38 "sent"); the `StoreWrite` check a test sets with [`store_write`](src/ipc.rs#L43 "store_write"); the console; idle and the `Deadline` clock |
| [`safe_forms.rs`](src/safe_forms.rs#L20 "ipc_send") | the safe wrappers of the real libc over these raw calls |

It has no tests of its own; `cargo test` in this directory builds it and runs 0 (2026-12-14). No capsule and no image links it.
