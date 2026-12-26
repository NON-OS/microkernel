# rtl8139_proofs libc_shim

A host stand-in for `nonos_libc`, named `nonos_libc` so the RTL8139 driver files that [`rtl8139_proofs`](../README.md) mounts build unchanged ([`userland/rtl8139_proofs/Cargo.toml:24`](../Cargo.toml#L24 "rtl8139_proofs_libc_shim")). It answers port I/O from a model the test attaches, lets a test switch entropy off, and logs every release and PCI Command write with what the part was doing at that instant, so a test can hold teardown to its order ([`steps.rs:19`](src/steps.rs#L19 "order")).

| Module | Stands in for |
|---|---|
| [`devices.rs`](src/devices.rs#L60 "mk_device_list"), [`claim.rs`](src/claim.rs#L26 "mk_device_claim") | the device list, the claim at epoch 1, the port grant |
| [`port.rs`](src/port.rs#L44 "attach") | `mk_pio_read` and `mk_pio_write`, answered by the attached model |
| [`dma.rs`](src/dma.rs#L50 "mk_dma_map") | DMA maps from a script of grants, with the flags each call asked for kept |
| [`entropy.rs`](src/entropy.rs#L41 "entropy") | `crypto_random`, with an off switch |
| [`pci.rs`](src/pci.rs#L46 "refuse_bus_master"), [`pci_write.rs`](src/pci_write.rs#L26 "mk_pci_config_write") | the Command register and its plain and masked writes, as the broker takes them |
| [`grants.rs`](src/grants.rs#L46 "given_back"), [`steps.rs`](src/steps.rs#L57 "watch") | the release calls and the ordered step log |
| [`ipc.rs`](src/ipc.rs#L34 "line_up_requests") | lined-up requests; when they run out the receive panics with `SERVED` to end a server loop |
| [`ordered.rs`](src/ordered.rs#L20 "dma_order") | the real register accessors and DMA barriers of the libc, mounted by path |
| [`clock.rs`](src/clock.rs#L28 "uptime_ms"), [`debug.rs`](src/debug.rs#L26 "mk_debug") | whole host milliseconds; the console |

It has no tests of its own; `cargo test` in this directory builds it and runs 0 (2026-12-14). No capsule and no image links it.
