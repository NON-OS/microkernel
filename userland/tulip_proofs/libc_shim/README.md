# tulip_proofs_libc_shim

The `nonos_libc` that the tulip (DEC 21140/21143) driver files see when `tulip_proofs` runs them on the host. Broker calls are recorded per thread; each test runs on its own thread, so nothing needs a lock.

Only [`tulip_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:19`](../Cargo.toml#L19 "tulip_proofs_libc_shim")). The real [libc](../../libc/README.md) calls the kernel, which a host test cannot do, so this crate answers each call the way the kernel would and records it for the test to read.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_libc") | Crate root; re-exports the modules below |
| [`deadline.rs`](src/deadline.rs#L17 "deadline") | The uptime `Deadline` the driver waits on, on the host clock |
| [`debug.rs`](src/debug.rs#L17 "console") | `mk_debug`: every line the driver logs, kept per thread |
| [`devices.rs`](src/devices.rs#L17 "device") | The device list and its BAR records, as a test sets them |
| [`dma.rs`](src/dma.rs#L17 "mk_dma_map") | `mk_dma_map` answered from a script, with the flags asked recorded |
| [`entropy.rs`](src/entropy.rs#L17 "crypto_random") | `crypto_random`, switchable per thread so a test can take entropy away |
| [`grants.rs`](src/grants.rs#L17 "recorded") | Device release, DMA unmap and MMIO unmap, recorded in order |
| [`pci.rs`](src/pci.rs#L17 "recorded") | The PCI command write, recorded, with a scripted answer |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe libc wrappers over the raw calls above |

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.
