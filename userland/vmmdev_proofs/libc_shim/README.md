# vmmdev_proofs_libc_shim

The `nonos_libc` that the VirtualBox guest device (VMMDev) driver files see when `vmmdev_proofs` runs them on the host. Each call is recorded per thread, and every test runs on a thread of its own.

Only [`vmmdev_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:18`](../Cargo.toml#L18 "vmmdev_proofs_libc_shim")). The real [libc](../../libc/README.md) calls the kernel, which a host test cannot do, so this crate answers each call the way the kernel would and records it for the test to read.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_libc") | Crate root; re-exports the modules below |
| [`broker.rs`](src/broker.rs#L17 "answered") | Claim, PCI command write and port grant, as the test scripts them |
| [`devices.rs`](src/devices.rs#L17 "device") | The device list, as a test sets it |
| [`dma.rs`](src/dma.rs#L17 "address") | The DMA grant on host memory at a bus address the test picks |
| [`dma_at.rs`](src/dma_at.rs#L17 "address") | Bus address to host memory, as the device engine reads it |
| [`input.rs`](src/input.rs#L17 "records") | Input event, a recording post, and the mounted libc `abs.rs` |
| [`ipc.rs`](src/ipc.rs#L17 "console") | The console and the sleep |
| [`mmio.rs`](src/mmio.rs#L17 "memory") | The event page: model memory mapped as BAR1 first page |
| [`pio.rs`](src/pio.rs#L17 "installed") | Port writes handed to the model the test installed |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe libc wrappers over the raw calls above |
| [`script.rs`](src/script.rs#L17 "answers") | How the broker answers this thread, and every call asked |

Some code is not faked but mounted from the shipping tree with `#[path]`, so the driver under test reaches it through the code it ships with: `userland/libc/src/surface_registry/abs.rs` ([`input.rs:22`](src/input.rs#L22 "abs")).

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.
