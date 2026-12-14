# rtsx_proofs libc_shim

A host stand-in for `nonos_libc`, named `nonos_libc` so the Realtek card reader driver files that [`rtsx_proofs`](../README.md) mounts build unchanged ([`Cargo.toml:17`](../Cargo.toml#L17 "rtsx_proofs_libc_shim")). Per test thread it gives a virtual clock, the console, broker claim, maps and release, DMA memory a modelled reader reaches by device address only while bus mastering is on, and the IPC the block service answers on. Every broker call and model event lands in one ordered list, so a test can hold a teardown to its order ([`lib.rs:21`](src/lib.rs#L21 "ordered")).

| Module | Stands in for |
|---|---|
| [`claim.rs`](src/claim.rs#L40 "mk_device_release") | claim at epoch 7; release clears bus mastering, then gives the device a turn, then drains every grant |
| [`command.rs`](src/command.rs#L44 "mk_pci_config_write") | the PCI command write, which a test can have refused |
| [`dma.rs`](src/dma.rs#L39 "mk_dma_map"), [`grants.rs`](src/grants.rs#L43 "live_grants") | DMA grants backed by host memory that is never freed, so a late access is caught |
| [`reach.rs`](src/reach.rs#L45 "dma_read"), [`tally.rs`](src/tally.rs#L40 "violations") | device-side access: blocked with bus mastering off, a violation outside every live grant |
| [`hook.rs`](src/hook.rs#L31 "set_device_hook"), [`events.rs`](src/events.rs#L26 "note") | what the reader does at teardown; the ordered event list |
| [`clock.rs`](src/clock.rs#L33 "mk_uptime_ms") | virtual time: a read costs one bus poll, a sleep what it asked |
| [`ipc.rs`](src/ipc.rs#L29 "push_request"), [`replies.rs`](src/replies.rs#L49 "take_sent") | queued requests with sender pid; every reply kept |
| [`caps.rs`](src/caps.rs#L30 "grant_cap"), [`mmio.rs`](src/mmio.rs#L27 "mk_mmio_map"), [`devices.rs`](src/devices.rs#L27 "set_devices") | capability answers, the register BAR map, the device list |

It has no tests of its own; `cargo test` in this directory builds it and runs 0 (2026-12-14). No capsule and no image links it.
