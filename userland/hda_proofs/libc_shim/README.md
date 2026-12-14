# hda_proofs_libc_shim

The `nonos_libc` that [`hda_proofs`](../README.md) links on the host in place
of the real libc, named `nonos_libc` so the mounted HD Audio driver files
resolve their `use` lines and `nonos_libc::` paths unchanged
([`Cargo.toml`](Cargo.toml)). Its point is the order of broker calls: each is
recorded with what the controller registers held at that moment, so a test
reads the teardown off the log ([`src/lib.rs:19`](src/lib.rs#L19 "broker")).
No capsule and no image links it.

| Module | What it stands in for |
|---|---|
| [`broker.rs`](src/broker.rs#L24 "Call") | the per-thread log of broker calls, each with the watched registers |
| [`grants.rs`](src/grants.rs#L30 "WINDOW") | claim, register window and DMA buffers a test offers; the interrupt is refused, so the driver polls |
| [`pci.rs`](src/pci.rs#L26 "MK_PCI_CFG_COMMAND"), [`pci_update.rs`](src/pci_update.rs#L27 "mk_pci_config_update") | the PCI Command register, plain and masked writes |
| [`records.rs`](src/records.rs#L21 "BUS_KIND_PCI") | the device list discovery reads |
| [`serve.rs`](src/serve.rs#L25 "MK_IRQ_WAIT_TIMED_OUT") | replies kept per thread, and an interrupt that never comes |
| [`debug.rs`](src/debug.rs#L23 "LOGGED") | the per-thread console |
| [`dma_sync.rs`](src/dma_sync.rs) | cache maintenance, a no-op on one coherent host buffer |

The DMA order and MMIO accessor files are mounted from the real libc
([`src/lib.rs:54`](src/lib.rs#L54 "path")). The shim has no tests of its own.
