# mpt_proofs_libc_shim

The `nonos_libc` that [`mpt_proofs`](../README.md) links on the host in place
of the real libc, under the mounted Fusion-MPT driver and `nonos_scsi_serve`
files ([`Cargo.toml`](Cargo.toml)). Every call is recorded per thread, and
every test runs on its own thread ([`src/lib.rs:17`](src/lib.rs#L17 "nonos_libc")).
No capsule and no image links it.

| Module | What it stands in for |
|---|---|
| [`broker.rs`](src/broker.rs#L22 "MK_PCI_CFG_COMMAND"), [`script.rs`](src/script.rs#L23 "Script") | claim, PCI Command write and port grants, answered as the test scripts them and logged in order |
| [`devices.rs`](src/devices.rs#L21 "BAR_KIND_MMIO") | the device list a test sets |
| [`pio.rs`](src/pio.rs#L21 "Ports") | port I/O, handed to the IOC model the test installed |
| [`dma.rs`](src/dma.rs#L25 "MK_DMA_MAP_DMA32"), [`dma_at.rs`](src/dma_at.rs#L23 "dma_at") | the DMA grant on host memory, and the bus address view the model reads through |
| [`ipc.rs`](src/ipc.rs#L23 "SENT") | the reply path, the `StoreWrite` answer, the console and the clock |

The shim has no tests of its own.
