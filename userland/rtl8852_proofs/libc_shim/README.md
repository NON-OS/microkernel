# rtl8852_proofs libc_shim

A host stand-in for `nonos_libc`, named `nonos_libc` so the RTL8852BE files that [`rtl8852_proofs`](../README.md) mounts resolve their `nonos_libc::` paths unchanged ([`Cargo.toml:19`](../Cargo.toml#L19 "rtl8852_proofs_libc_shim")). It answers as a machine without the card: the device list is empty and every claim, map and config write is refused ([`broker.rs:3`](src/broker.rs#L3 "broker")); the proofs build the chip over host memory instead.

| Module | Stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L8 "dma_order") | the real register accessors and DMA barriers, mounted by path |
| [`broker.rs`](src/broker.rs#L19 "mk_device_list") | refused broker calls and the PCI and DMA flag constants |
| [`console.rs`](src/console.rs#L14 "mk_debug") | every console write kept, one entry each, so a proof can read what the serial port would show; `mk_exit` |
| [`services.rs`](src/services.rs#L15 "crypto_random") | randomness (with a dry switch), the service table and the inbox of the serve stage |

It has no tests of its own; `cargo test` in this directory builds it and runs 0 (2026-12-14). No capsule and no image links it.
