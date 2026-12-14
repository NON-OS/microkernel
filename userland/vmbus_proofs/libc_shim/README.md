# vmbus_proofs_libc_shim

The `nonos_libc` that the VMBus core files see when `vmbus_proofs` runs them on the host. Its SynIC calls are served as the kernel serves them: refused unless the caller holds the VMBus root, and each post held to the kernel check and channel table, both mounted by path from the kernel source.

Only [`vmbus_proofs`](../) links it, as a dev-dependency in place of the real crate ([`Cargo.toml:18`](../Cargo.toml#L18 "vmbus_proofs_libc_shim")). The real [libc](../../libc/README.md) calls the kernel, which a host test cannot do, so this crate answers each call the way the kernel would and records it for the test to read.

| Module | What it stands in for |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_libc") | Crate root; mounts the kernel channel table, registers and post check |
| [`broker.rs`](src/broker.rs#L17 "recorded") | The claim on the VMBus root, recorded with every broker call |
| [`devices.rs`](src/devices.rs#L17 "device") | The device list, as a test sets it |
| [`dma.rs`](src/dma.rs#L17 "address") | Grants on host memory at the bus address the test picks |
| [`hv.rs`](src/hv.rs#L17 "refused") | SynIC calls checked as the kernel checks them, passed to the test host |
| [`ipc.rs`](src/ipc.rs#L17 "console") | The console and a virtual clock that a sleep moves on |
| [`safe_forms.rs`](src/safe_forms.rs#L17 "forms") | The safe libc wrappers over the raw calls above |
| [`script.rs`](src/script.rs#L17 "answers") | How the broker answers this thread, and every call asked |

Some code is not faked but mounted from the shipping tree with `#[path]`, so the driver under test reaches it through the code it ships with: `src/arch/x86_64/hypervisor/hv/channels.rs` ([`lib.rs:27`](src/lib.rs#L27 "channels")); `src/arch/x86_64/hypervisor/hv/regs.rs` ([`lib.rs:30`](src/lib.rs#L30 "regs")); `src/arch/x86_64/hypervisor/hv/vmbus_out.rs` ([`lib.rs:33`](src/lib.rs#L33 "vmbus_out")).

It has no tests of its own; the proofs in the parent crate test through it. A call that the mounted driver files make and the shim does not provide is a build error there, never a silent default.
