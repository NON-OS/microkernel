# virtio_input_proofs_libc_shim

The `nonos_libc` that the virtio-input driver files see when `virtio_input_proofs` runs them on the host: the input event and its kinds, a post that records each event per thread, and the absolute-range file of libc, mounted from its source.

Only [`virtio_input_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:19`](../Cargo.toml#L19 "virtio_input_proofs_libc_shim")). The real [libc](../../libc/README.md) calls the kernel, which a host test cannot do, so this crate answers each call the way the kernel would and records it for the test to read.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_libc") | Crate root; input event, kinds, the recording post, the mounted `abs.rs` |
| [`dma.rs`](src/dma.rs#L17 "broker") | The DMA grant at a length a test may choose, every release recorded |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe libc wrappers over the raw calls above |

Some code is not faked but mounted from the shipping tree with `#[path]`, so the driver under test reaches it through the code it ships with: `userland/libc/src/surface_registry/abs.rs` ([`lib.rs:28`](src/lib.rs#L28 "abs")).

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.
