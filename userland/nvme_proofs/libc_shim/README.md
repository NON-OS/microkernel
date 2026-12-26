# nvme_proofs/libc_shim

This crate stands in for `nonos_libc` (its library name is `nonos_libc`, package `nvme_proofs_libc_shim`) under the NVMe driver files that [nvme_proofs](../README.md) mounts, so those files build and run on the host unchanged ([`lib.rs:17`](src/lib.rs#L17 "nonos_libc")). Its only user is `nvme_proofs` (its `Cargo.toml`). Everything is per thread, so each test has its own clock, memory and record.

| File | What it fakes |
|---|---|
| [`userland/nvme_proofs/libc_shim/src/dma.rs:53`](src/dma.rs#L53 "mk_dma_map") | DMA grants as zeroed, page-aligned host memory at the address the driver is told; unmap is only recorded, so a test can read what a dropped queue held |
| [`src/clock.rs`](src/clock.rs#L48 "mk_uptime_ms") | a clock that moves only when read, so a 30 s budget runs out in microseconds ([`clock.rs:17`](src/clock.rs#L17 "clock")) |
| [`src/irq.rs`](src/irq.rs#L47 "mk_irq_wait") | the interrupt wait over a count the fake controller raises; each wait timeout must be 1 or 2 ms ([`irq.rs:23`](src/irq.rs#L23 "timeout")) |
| [`src/device.rs`](src/device.rs#L49 "mk_device_claim"), [`src/grants.rs`](src/grants.rs#L22 "mk_device_release") | claim, BAR0 map, MSI-X bind and their releases, recorded in order |
| [`src/pci.rs`](src/pci.rs#L37 "mk_pci_config_write") | the Command register write, so teardown tests see Bus Master go off last |
| [`src/calls.rs`](src/calls.rs#L57 "calls"), `debug.rs`, `idle.rs` | the call record, the console and counted idles |
| `safe_forms.rs` | the safe forms `nonos_libc` gives; `dma_order.rs` and `mmio_access.rs` are mounted from the real libc |

It has no tests of its own (0 run here on 2026-12-14); run `cargo test --manifest-path userland/nvme_proofs/Cargo.toml` for the proofs that use it.
