# vmxnet3_proofs

Host proofs for the vmxnet3 driver. Every driver file below is the shipping
source, included by path; only the 32-bit window under `regs` is replaced,
by a model of the device that answers each access as vmxnet3_defs.h and
The vmxnet3 describe of QEMU.

The code under test is [capsule_driver_vmxnet3](../capsule_driver_vmxnet3/README.md).

## Tests

```
cargo test --manifest-path userland/vmxnet3_proofs/Cargo.toml
```

22 tests:

| File | Tests | What it shows |
|---|---|---|
| `src/tests/batch.rs` | 2 | `OP_RX_BATCH` bodies: a count, then each frame behind its length, at most BATCH_MAX_FRAMES at once, with every slot handed back as it is emptied |
| `src/tests/bring_up.rs` | 2 | A good device, brought up: revision 1 selected, the device reset first, the drawn address set, the layout accepted, every ring 0 slot but one handed over, and the filter applied after activation |
| `src/tests/command.rs` | 2 | The PCI command step: Bus Master, memory decode and the silenced pin in one write to the command register under the epoch of the claim, and a refusal that gives the claim back |
| `src/tests/grants.rs` | 3 | DMA grants: narrowed by direction where the broker knows the bits, and asked again without them where it does not |
| `src/tests/health.rs` | 2 | What the health check reads: the queue status the device writes on GET_QUEUE_STATUS, and the queue error bits in the event cause word |
| `src/tests/layout.rs` | 2 | The shared area against vmxnet3_defs.h, byte by byte, independent of the device model reading of it |
| `src/tests/order.rs` | 1 | What must be in place before ACTIVATE_DEV reads it |
| `src/tests/receive.rs` | 3 | Frames in: whole frames come back with their slot, dropped ones free their slot, a forged completion is ignored, and the queue keeps running across many generation flips |
| `src/tests/refusals.rs` | 3 | Devices that fail the driver: an error that names the step, the device quiesced and reset before any grant goes back, and every grant returned |
| `src/tests/transmit.rs` | 2 | Frames out: padded to the wire minimum, sent whole and in order across many generation flips, slots reclaimed from completions, and a ring the device has not completed is full |

Every `*_proofs` crate with a Cargo.lock runs in the flake checks
(`tools/nix/checks.nix`).
Fuzz targets are in [fuzz/](fuzz/README.md).
The libc under the mounted files is [libc_shim/](libc_shim/README.md).

## Limits

The device is a model after vmxnet3_defs.h and QEMU vmxnet3; no test runs
under VMware.
