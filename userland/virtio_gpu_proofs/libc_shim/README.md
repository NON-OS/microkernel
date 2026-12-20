# virtio_gpu_proofs_libc_shim

The `nonos_libc` that the virtio-gpu driver files see when `virtio_gpu_proofs` runs them on the host. Replies, debug lines, releases and PCI command writes are kept for the test rather than made, and DMA grants are host memory a test reads back. There is no `mk_exit`: an included file that called it would not build.

Only [`virtio_gpu_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:20`](../Cargo.toml#L20 "virtio_gpu_proofs_libc_shim")). The real [libc](../../libc/README.md) calls the kernel, which a host test cannot do, so this crate answers each call the way the kernel would and records it for the test to read.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_libc") | Crate root; mounts the libc register accessors and DMA barriers |
| [`debug.rs`](src/debug.rs#L17 "Debug") | Debug lines kept for the test |
| [`dma.rs`](src/dma.rs#L17 "grants") | Zeroed host-memory grants whose device address is the host address |
| [`held.rs`](src/held.rs#L17 "grants") | Grants still held, unmap, and a per-thread reset |
| [`pci.rs`](src/pci.rs#L17 "register") | PCI command writes, each shown to the test at the moment made |
| [`release.rs`](src/release.rs#L17 "counted") | Device release, counted and shown to the test as it happens |
| [`reply.rs`](src/reply.rs#L17 "Replies") | Replies kept for the test |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe libc wrappers over the raw calls above |
| [`yield_hook.rs`](src/yield_hook.rs#L16 "device") | `mk_yield` with a test device step hung on it |

Some code is not faked but mounted from the shipping tree with `#[path]`, so the driver under test reaches it through the code it ships with: `userland/libc/src/broker/dma_order.rs` ([`userland/virtio_gpu_proofs/libc_shim/src/lib.rs:60`](src/lib.rs#L60 "dma_order")); `userland/libc/src/broker/mmio_access.rs` ([`userland/virtio_gpu_proofs/libc_shim/src/lib.rs:62`](src/lib.rs#L62 "mmio_access")).

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.
