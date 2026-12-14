# storvsc_proofs_libc_shim

The `nonos_libc` that the storvsc driver and the `nonos_scsi_serve` files see when `storvsc_proofs` runs them on the host. Each call is recorded per thread, and every test runs on a thread of its own, so tests never see one another.

Only [`storvsc_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:24`](../Cargo.toml#L24 "storvsc_proofs_libc_shim")). The real [libc](../../libc/README.md) calls the kernel, which a host test cannot do, so this crate answers each call the way the kernel would and records it for the test to read.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_libc") | Crate root; re-exports the modules below under the names libc uses |
| [`devices.rs`](src/devices.rs#L17 "device") | `mk_device_list`: the device records a test sets |
| [`ipc.rs`](src/ipc.rs#L17 "StoreWrite") | The reply path (every send kept), the StoreWrite answer of `mk_cap_check`, the console and the clock |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe libc wrappers over the raw calls above, at the paths libc gives them |

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.
