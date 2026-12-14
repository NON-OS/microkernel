# xhci_proofs_libc_shim

The `nonos_libc` that the xHCI driver files see when `xhci_proofs` runs them on the host. It stands in rather than stubs out: `Deadline` keeps real time, DMA grants are host memory placed above 4 GiB on the bus so a driver that passes a virtual or truncated address fails, and every give-back is logged in order with what a probe saw at that moment.

Only [`xhci_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:26`](../Cargo.toml#L26 "xhci_proofs_libc_shim")). The real [libc](../../libc/README.md) calls the kernel, which a host test cannot do, so this crate answers each call the way the kernel would and records it for the test to read.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_libc") | Crate root; mounts the libc wait module |
| [`broker.rs`](src/broker.rs#L17 "device"), [`devices.rs`](src/devices.rs#L2 "MkDeviceList"), [`process.rs`](src/process.rs#L17 "Processes") | One device per test thread: claim, `MkDeviceList` by broker class as the kernel answers it, every pid alive until a test ends it |
| [`pci_command.rs`](src/pci_command.rs#L17 "register"), [`pci_config.rs`](src/pci_config.rs#L17 "registers"), [`pci_config_write.rs`](src/pci_config_write.rs#L17 "pci_config") | PCI Command written only after earlier register writes land; offered config registers; masked writes refused outside admitted bits |
| [`dma.rs`](src/dma.rs#L17 "aligned"), [`grants.rs`](src/grants.rs#L17 "grants"), [`dma_refuse.rs`](src/dma_refuse.rs#L17 "broker"), [`unmap.rs`](src/unmap.rs#L17 "recorded") | Page-aligned zeroed grants in bus windows above 4 GiB (`dma_host`), a broker out of memory, and unmap |
| [`device_dma.rs`](src/device_dma.rs#L17 "controller") | Device reads of memory; a master abort with Bus Master off |
| [`irq.rs`](src/irq.rs#L17 "Interrupt"), [`irq_wait.rs`](src/irq_wait.rs#L17 "interrupt") | Binding the interrupt kinds a test offers; a bound wait runs to its timeout, any other is refused |
| [`clock.rs`](src/clock.rs#L17 "deadline") | Deadline on the host clock; yields and sleeps counted per thread |
| [`log.rs`](src/log.rs#L17 "driver") | The ordered log of give-backs, each with what a register probe saw |
| [`mmio.rs`](src/mmio.rs#L17 "register"), [`ordered.rs`](src/ordered.rs#L17 "accessors") | The register window a test offers, reached through the real libc ordered accessors |
| [`ipc.rs`](src/ipc.rs#L17 "instead"), [`said.rs`](src/said.rs#L17 "console") | Server IPC run by the test with every reply kept; debug lines kept |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe libc wrappers over the raw calls above |

Some code is not faked but mounted from the shipping tree with `#[path]`, so the driver under test reaches it through the code it ships with: `userland/libc/src/broker/types/bar.rs` ([`devices.rs:10`](src/devices.rs#L10 "bar")); `userland/libc/src/broker/types/bus.rs` ([`devices.rs:12`](src/devices.rs#L12 "bus")); `userland/libc/src/broker/types/device.rs` ([`devices.rs:14`](src/devices.rs#L14 "device")); `userland/libc/src/wait/mod.rs` ([`lib.rs:48`](src/lib.rs#L48 "wait")); `userland/libc/src/broker/dma_order.rs` ([`ordered.rs:20`](src/ordered.rs#L20 "dma_order")); `userland/libc/src/broker/mmio_access.rs` ([`ordered.rs:22`](src/ordered.rs#L22 "mmio_access")).

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.
