# virtio_blk_proofs_libc_shim

The `nonos_libc` that the virtio-blk driver files see when `virtio_blk_proofs` runs them on the host. The interrupt line and the clock are one model: a wait on the line takes the time the test script says and the clock moves by that much, so a wait bounded by time and one bounded by a count of wakes behave as on a machine.

Only [`virtio_blk_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:19`](../Cargo.toml#L19 "virtio_blk_proofs_libc_shim")). The real [libc](../../libc/README.md) calls the kernel, which a host test cannot do, so this crate answers each call the way the kernel would and records it for the test to read.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_libc") | Crate root; mounts the libc bring-up schedule and register accessors |
| [`broker.rs`](src/broker.rs#L17 "config") | Claim, release and PCI config space as the test presents it |
| [`clock.rs`](src/clock.rs#L17 "uptime"), [`line.rs`](src/line.rs#L17 "interrupt"), [`irq.rs`](src/irq.rs#L17 "interrupt") | The one model of clock and interrupt line: a per-thread uptime from zero, the line sequence and script, and `MkIrqWait`, `MkIrqPoll`, `MkIrqAck` answered from it |
| [`consts.rs`](src/consts.rs#L17 "register") | Flag and register constants copied from libc, each checked by `abi_tests` |
| [`debug.rs`](src/debug.rs#L17 "Debug"), [`device.rs`](src/device.rs#L17 "whatever"), [`exit.rs`](src/exit.rs#L17 "capsule") | Debug lines kept; the device list the test presents; `mk_exit` unwinding the test thread |
| [`dma.rs`](src/dma.rs#L17 "aligned"), [`memory.rs`](src/memory.rs#L17 "device") | Zeroed, page-aligned grants below 4 GiB, and the device side that reads and writes inside grants only |
| [`events.rs`](src/events.rs#L17 "driver") | Every broker request in order, with a hook run at that moment |
| [`grants.rs`](src/grants.rs#L17 "interrupt") | MMIO refused, port grants given, offered interrupt kinds bound |
| [`pio.rs`](src/pio.rs#L17 "answered") | Port I/O handed to the device model the test attaches |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe libc wrappers over the raw calls above |
| [`types.rs`](src/types.rs#L17 "defines") | The broker record types, as libc defines them |

Some code is not faked but mounted from the shipping tree with `#[path]`, so the driver under test reaches it through the code it ships with: `userland/libc/src/bringup/mod.rs` ([`lib.rs:28`](src/lib.rs#L28 "bringup")); `userland/libc/src/broker/dma_order.rs` ([`lib.rs:70`](src/lib.rs#L70 "dma_order")); `userland/libc/src/broker/mmio_access.rs` ([`lib.rs:72`](src/lib.rs#L72 "mmio_access")); `userland/libc/src/broker/types/bar.rs` ([`types.rs:19`](src/types.rs#L19 "bar")); `userland/libc/src/broker/types/bus.rs` ([`types.rs:21`](src/types.rs#L21 "bus")); `userland/libc/src/broker/types/device.rs` ([`types.rs:23`](src/types.rs#L23 "device")); `userland/libc/src/broker/types/dma.rs` ([`types.rs:25`](src/types.rs#L25 "dma")); `userland/libc/src/broker/types/irq.rs` ([`types.rs:27`](src/types.rs#L27 "irq")); `userland/libc/src/broker/types/mmio.rs` ([`types.rs:29`](src/types.rs#L29 "mmio")); `userland/libc/src/broker/types/pio.rs` ([`types.rs:31`](src/types.rs#L31 "pio")).

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.
