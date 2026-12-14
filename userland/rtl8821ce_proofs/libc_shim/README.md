# rtl8821ce_proofs libc_shim

A host stand-in for `nonos_libc`, named `nonos_libc` so the RTL8821CE files that [`rtl8821ce_proofs`](../README.md) mounts resolve their `nonos_libc::` paths unchanged ([`Cargo.toml:17`](../Cargo.toml#L17 "rtl8821ce_proofs_libc_shim")). It answers as a machine without the card: every list, claim and map is refused ([`broker.rs:19`](src/broker.rs#L19 "mk_device_list")), and the proofs build the radio over host memory instead.

| Module | Stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L7 "dma_order") | the real register accessors and DMA barriers, mounted by path |
| [`types.rs`](src/types.rs#L5 "bar") | the broker record layouts of the real libc, mounted by path |
| [`broker.rs`](src/broker.rs#L13 "MK_DMA_MAP_DMA32") | refused broker calls and the PCI and DMA flag constants |
| [`services.rs`](src/services.rs#L13 "crypto_random") | randomness, the service table (`net.core` pid set by the test) and the inbox of the serve stage |
| [`time.rs`](src/time.rs#L13 "mk_uptime_ms") | a clock that moves one millisecond per read and per idle millisecond |

It has no tests of its own; `cargo test` in this directory builds it and runs 0 (2026-12-14). No capsule and no image links it.
