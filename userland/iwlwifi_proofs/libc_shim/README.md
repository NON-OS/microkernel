# iwlwifi_proofs_libc_shim

The `nonos_libc` that [`iwlwifi_proofs`](../README.md) and its fuzz targets
link on the host for the release path of the iwlwifi bring-up, named
`nonos_libc` so the mounted driver files resolve unchanged
([`Cargo.toml`](Cargo.toml)). Each release call records what it was handed:
a failed attempt must give back every grant and the claim, or the next attempt
is refused its own leftover claim ([`src/lib.rs:17`](src/lib.rs#L17 "release")).
No capsule and no image links it.

| Item | What it stands in for |
|---|---|
| [`mk_device_release`](src/lib.rs#L49 "mk_device_release"), [`mk_dma_unmap`](src/lib.rs#L52 "mk_dma_unmap"), [`mk_irq_unbind`](src/lib.rs#L55 "mk_irq_unbind"), [`mk_mmio_unmap`](src/lib.rs#L58 "mk_mmio_unmap") | the four release calls, read back in order with `given_back` |
| [`src/pci.rs`](src/pci.rs#L40 "mk_device_claim") | the claim and Command register writes, logged in the same order, so a proof sees Bus Master on only after the chip woke and off before any grant goes back |
| [`Deadline`](src/lib.rs#L63 "Deadline") | the register wait deadline, on the host clock |
| [`src/shipped.rs`](src/shipped.rs#L21 "dma_order") | the real libc register accessors and DMA barriers, mounted |

The shim has no tests of its own.
