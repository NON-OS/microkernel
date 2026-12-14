# buslogic_proofs libc_shim

A host stand-in for `nonos_libc`, built under that crate name so the BusLogic driver files and `nonos_scsi_serve` compile unchanged on the host ([`Cargo.toml:15`](Cargo.toml#L15 "nonos_libc")). Its only user is [`buslogic_proofs`](../README.md) ([`../Cargo.toml:21`](../Cargo.toml#L21 "libc_shim")).

It exists because broker calls trap into the kernel. Here each is answered as the test scripts it and recorded in order, per thread, since every test runs on its own thread ([`src/lib.rs:18`](src/lib.rs#L18 "thread")). Port I/O goes to the installed adapter model at grant 50 plus the BAR ([`src/pio.rs:17`](src/pio.rs#L17 "grant")).

| File | Stands in for |
|---|---|
| [`src/broker.rs`](src/broker.rs) | claim, PCI command write, port grants |
| [`src/devices.rs`](src/devices.rs) | the device list a test sets |
| [`src/pio.rs`](src/pio.rs) | port I/O into the model |
| [`src/dma.rs`](src/dma.rs), [`src/dma_at.rs`](src/dma_at.rs) | the DMA grant on host memory and the bus-to-host lookup |
| [`src/ipc.rs`](src/ipc.rs) | reply path, the StoreWrite answer, console and clock |
| [`src/script.rs`](src/script.rs) | scripted answers and the call log |
| [`src/safe_forms.rs`](src/safe_forms.rs) | the safe wrappers under the names libc gives them |

The PCI command judge is shared from the PIIX IDE shim by path ([`src/lib.rs:21`](src/lib.rs#L21 "command_judge")). The layout matches the [AC'97 stand-in](../../ac97_proofs/libc_shim/README.md).

## Limits

It models no hardware itself and enforces no capability; a call succeeds or fails only as the test scripts it.
