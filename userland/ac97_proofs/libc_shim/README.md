# ac97_proofs libc_shim

A host stand-in for `nonos_libc`, built under that crate name so the AC'97 driver files compile unchanged on the host ([`Cargo.toml:15`](Cargo.toml#L15 "nonos_libc")). Its only user is [`ac97_proofs`](../README.md) ([`../Cargo.toml:18`](../Cargo.toml#L18 "libc_shim")).

It exists because the real broker calls trap into the kernel. Here each call is answered as the test scripts it and recorded in order, per thread, since every test runs on its own thread ([`src/lib.rs:18`](src/lib.rs#L18 "thread")).

| File | Stands in for |
|---|---|
| [`src/broker.rs`](src/broker.rs) | device claim and release, PCI command writes, port grants |
| [`src/devices.rs`](src/devices.rs) | the device list a test sets |
| [`src/pio.rs`](src/pio.rs) | port I/O, routed to the installed model: grant 50 the mixer window, 51 the bus master window |
| [`src/dma.rs`](src/dma.rs), [`src/dma_at.rs`](src/dma_at.rs) | the DMA grant on host memory and the bus-to-host lookup |
| [`src/ipc.rs`](src/ipc.rs) | the reply path, console and clock |
| [`src/script.rs`](src/script.rs) | the scripted answers and the call log |
| [`src/safe_forms.rs`](src/safe_forms.rs) | the safe wrappers under the names libc gives them |

The PCI command judge is shared from the PIIX IDE shim by path ([`src/lib.rs:21`](src/lib.rs#L21 "command_judge")).

## Limits

It models no hardware itself and enforces no capability; a call succeeds or fails only as the test scripts it.
