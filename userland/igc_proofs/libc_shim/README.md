# igc_proofs_libc_shim

The `nonos_libc` that [`igc_proofs`](../README.md) and its fuzz targets link
on the host in place of the real libc, named `nonos_libc` so the mounted igc
driver files resolve their `use` lines unchanged ([`Cargo.toml`](Cargo.toml),
[`src/lib.rs:24`](src/lib.rs#L24 "broker")). It depends on `nonos_devmodel` so
that a deadline waits for the turn of the running device model. No capsule
and no image links it.

| Module | What it stands in for |
|---|---|
| [`clock.rs`](src/clock.rs#L29 "START") | deadline and sleep in whole milliseconds since the first look, as the real clock counts |
| [`look.rs`](src/look.rs#L24 "Part") | a test part acting on each look at the clock, to undo a write before its read |
| [`entropy.rs`](src/entropy.rs#L24 "AVAILABLE") | the station address source, switchable off |
| [`devices.rs`](src/devices.rs#L22 "BUS_KIND_PCI"), [`mmio.rs`](src/mmio.rs#L22 "MmioMapOut") | the broker device list, and a BAR map that may be short |
| [`pci.rs`](src/pci.rs#L25 "MK_PCI_CFG_COMMAND"), [`pci_write.rs`](src/pci_write.rs#L26 "mk_pci_config_write") | the PCI Command register in its plain and masked write forms |
| [`broker.rs`](src/broker.rs#L27 "GIVEN_BACK"), [`steps.rs`](src/steps.rs#L29 "Part") | releases, logged with Bus Master and the part state at each step |
| [`ipc.rs`](src/ipc.rs#L24 "SERVED"), [`console.rs`](src/console.rs#L23 "LINES") | scripted IPC requests with kept replies, and the per-thread console |

The DMA order and MMIO accessor files are mounted from the real libc
([`src/lib.rs:52`](src/lib.rs#L52 "path")). The shim has no tests of its own.
