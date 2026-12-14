# rtl8169_proofs libc_shim

A host stand-in for `nonos_libc`, named `nonos_libc` so the RTL8169 driver files that [`rtl8169_proofs`](../README.md) mounts build unchanged ([`Cargo.toml:26`](../Cargo.toml#L26 "rtl8169_proofs_libc_shim")). The call that matters is `crypto_random`: the station address is drawn from it, and with no entropy the driver must program no address at all, so a test can switch it off ([`lib.rs:19`](src/lib.rs#L19 "crypto_random")).

| Module | Stands in for |
|---|---|
| [`devices.rs`](src/devices.rs#L60 "mk_device_list"), [`broker.rs`](src/broker.rs#L50 "mk_device_claim") | the device list, the claim at epoch 1, BAR0 mapped onto a window the test names, DMA maps with flags kept |
| [`entropy.rs`](src/entropy.rs#L40 "entropy") | `crypto_random`, with an off switch |
| [`pci.rs`](src/pci.rs#L46 "refuse_bus_master"), [`pci_write.rs`](src/pci_write.rs#L26 "mk_pci_config_write") | the Command register and its two write forms |
| [`release.rs`](src/release.rs#L45 "given_back"), [`steps.rs`](src/steps.rs#L57 "watch") | release calls, each logged with the state of the part |
| [`ipc.rs`](src/ipc.rs#L34 "line_up_requests") | lined-up requests ending in a `SERVED` panic |
| [`time.rs`](src/time.rs#L25 "mk_uptime_ms"), [`debug.rs`](src/debug.rs#L23 "mk_debug") | host monotonic milliseconds and the real `Deadline`; the console |

It has no tests of its own; `cargo test` in this directory builds it and runs 0 (2026-12-14). No capsule and no image links it.
