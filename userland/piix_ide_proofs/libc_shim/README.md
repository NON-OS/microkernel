# piix_ide_proofs/libc_shim

This crate stands in for `nonos_libc` (library name `nonos_libc`, package `piix_ide_proofs_libc_shim`) under the PIIX IDE driver files that [piix_ide_proofs](../README.md) mounts, so they build and run on the host unchanged ([`lib.rs:17`](src/lib.rs#L17 "nonos_libc")). Its only user is `piix_ide_proofs` (its `Cargo.toml`). Every broker call is recorded per thread, and every test runs on its own thread.

| File | What it fakes |
|---|---|
| [`src/broker.rs`](src/broker.rs#L36 "mk_device_claim") | claim, PCI command writes and port grants, answered as the test scripts them |
| [`src/command_judge.rs`](src/command_judge.rs#L60 "write") | the kernel judgement of a Command write, from its own `command_rule.rs` and `command_bits.rs` mounted by path, for a capsule holding Dma and not Mmio, starting from firmware value 0x0003 ([`command_judge.rs:17`](src/command_judge.rs#L17 "judgement")) |
| [`src/pio.rs`](src/pio.rs#L21 "Ports") | port I/O handed to the model the test installs |
| [`src/dma.rs`](src/dma.rs#L48 "mk_dma_map"), [`src/dma_at.rs`](src/dma_at.rs#L23 "dma_at") | the DMA grant on host memory, and the bus-address view the model reads through |
| [`src/ipc.rs`](src/ipc.rs#L29 "mk_ipc_send") | replies, the StoreWrite answer, console, clock |
| [`src/devices.rs`](src/devices.rs#L53 "set_devices"), [`src/script.rs`](src/script.rs#L23 "Script") | the device list and the scripted broker answers |
| `safe_forms.rs` | the safe forms `nonos_libc` gives |

It has no tests of its own (0 run here on 2026-12-14); run `cargo test --manifest-path userland/piix_ide_proofs/Cargo.toml` for the proofs that use it.
