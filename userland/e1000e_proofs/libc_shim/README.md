# e1000e_proofs_libc_shim

The `nonos_libc` that [`e1000e_proofs`](../README.md) and its fuzz targets
link on the host in place of the real libc, so the mounted e1000e driver
files resolve their `use` lines unchanged ([`Cargo.toml`](Cargo.toml)). Each
call is backed by state a test sets or reads ([`src/lib.rs:23`](src/lib.rs#L23 "clock")).
No capsule and no image links it.

| Module | What it stands in for |
|---|---|
| [`clock.rs`](src/clock.rs#L24 "Deadline") | uptime and idle sleep on the host clock, in step with the device model |
| [`entropy.rs`](src/entropy.rs#L25 "ENTROPY") | `crypto_random`, switchable off to test the no-factory-address rule |
| [`devices.rs`](src/devices.rs#L22 "BUS_KIND_PCI"), [`mmio.rs`](src/mmio.rs#L22 "MmioMapOut"), [`pci.rs`](src/pci.rs#L24 "RING_STATUS") | the broker device list, a BAR map that may be short, config reads |
| [`command.rs`](src/command.rs#L25 "MK_PCI_CFG_COMMAND"), [`command_write.rs`](src/command_write.rs#L26 "mk_pci_config_write") | the PCI Command register in its plain and masked write forms |
| [`release.rs`](src/release.rs#L27 "GIVEN_BACK"), [`steps.rs`](src/steps.rs#L29 "Part") | grant release, logged with Bus Master and the part state at each step |
| [`ipc.rs`](src/ipc.rs#L24 "SERVED"), [`debug.rs`](src/debug.rs#L23 "LINES") | scripted IPC requests with kept replies, and a per-thread console |

The DMA order and MMIO accessor files are mounted from the real libc
([`src/lib.rs:51`](src/lib.rs#L51 "path")). The shim has no tests of its own.
