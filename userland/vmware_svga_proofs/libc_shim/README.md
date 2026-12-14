# vmware_svga_proofs_libc_shim

The `nonos_libc` that the SVGA II display driver files see when `vmware_svga_proofs` runs them on the host. Grants are numbered and each release is recorded in order, per thread.

Only [`vmware_svga_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:17`](../Cargo.toml#L17 "vmware_svga_proofs_libc_shim")). The real [libc](../../libc/README.md) calls the kernel, which a host test cannot do, so this crate answers each call the way the kernel would and records it for the test to read.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_libc") | Crate root; re-exports the modules below |
| [`broker.rs`](src/broker.rs#L17 "recorded") | Claim and the port grant, recorded with every broker call |
| [`devices.rs`](src/devices.rs#L17 "device") | The device list, as a test sets it |
| [`ipc.rs`](src/ipc.rs#L17 "console") | The reply path, the console and the clock |
| [`mmio.rs`](src/mmio.rs#L17 "memory") | MMIO maps over host memory a test sets as a BAR |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe libc wrappers over the raw calls above |
| [`surface.rs`](src/surface.rs#L17 "Anonymous") | Anonymous memory and the surface registry |
| [`surface_registry.rs`](src/surface_registry.rs#L17 "MkSurfaceShare") | `MkSurfaceShare`, each share and its receiver kept per thread |

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.
