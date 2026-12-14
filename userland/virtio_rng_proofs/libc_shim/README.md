# virtio_rng_proofs_libc_shim

The `nonos_libc` that the virtio-rng driver files see in `virtio_rng_proofs`. It is the real libc register accessors and DMA barriers, mounted from source, and nothing else.

Only [`virtio_rng_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:24`](../Cargo.toml#L24 "virtio_rng_proofs_libc_shim")). The proof crate supplies the register window and DMA memory itself; the shim gives the driver the same ordered accessors it ships with.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_libc") | Mounts `dma_order.rs` and `mmio_access.rs` from libc and re-exports them |

Some code is not faked but mounted from the shipping tree with `#[path]`, so the driver under test reaches it through the code it ships with: `userland/libc/src/broker/dma_order.rs` ([`lib.rs:21`](src/lib.rs#L21 "dma_order")); `userland/libc/src/broker/mmio_access.rs` ([`lib.rs:23`](src/lib.rs#L23 "mmio_access")).

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.
