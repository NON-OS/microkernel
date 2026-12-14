# virtio_scsi_proofs_libc_shim

The `nonos_libc` that the virtio-scsi driver and the `nonos_scsi_serve` files see when `virtio_scsi_proofs` runs them on the host. Each call is recorded per thread, and every test runs on a thread of its own.

Only [`virtio_scsi_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:21`](../Cargo.toml#L21 "virtio_scsi_proofs_libc_shim")). The real [libc](../../libc/README.md) calls the kernel, which a host test cannot do, so this crate answers each call the way the kernel would and records it for the test to read.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_libc") | Crate root; re-exports the modules below |
| [`devices.rs`](src/devices.rs#L17 "device") | The device list and BAR records, as a test sets them |
| [`ipc.rs`](src/ipc.rs#L17 "StoreWrite") | The reply path, the StoreWrite answer, the console and the clock |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe libc wrappers over the raw calls above |

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.
