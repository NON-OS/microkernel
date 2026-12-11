# pcnet_proofs

Host proofs for the AMD PCnet driver. Every driver file below is the
shipping source, included by path; only the sixteen-bit window under `regs`
is replaced, by a model of the part that answers each access the way the
Am79C970A data sheet and the pcnet describe of QEMU.

The code under test is [capsule_driver_pcnet](../capsule_driver_pcnet/README.md).

## Tests

```
cargo test --manifest-path userland/pcnet_proofs/Cargo.toml
```

27 tests:

| File | Tests | What it shows |
|---|---|---|
| `src/tests/batch.rs` | 2 | `OP_RX_BATCH` bodies: a count, then each frame behind its length, at most BATCH_MAX_FRAMES at once, with dropped frames freeing their slots |
| `src/tests/bring_up.rs` | 3 | A good part, brought up: the init block is the one the data sheet lays out, every receive buffer is that of the part, and the APROM is never read |
| `src/tests/command.rs` | 2 | The PCI command step: Bus Master, memory decode and the silenced pin in one write to the command register under the epoch of the claim, and a refusal that gives the claim back |
| `src/tests/grants.rs` | 4 | DMA grants: always below 4 GiB, narrowed by direction where the broker knows the bits, and asked again without them where it does not |
| `src/tests/pure.rs` | 5 | The arithmetic the part depends on, against the data sheet layouts |
| `src/tests/receive.rs` | 3 | Frames in: the FCS cut off, a bad frame dropped but its slot recycled, and a ring the driver has emptied filling again once slots go back |
| `src/tests/refusals.rs` | 5 | Parts that fail the driver, and what the driver leaves behind: an error that names the step, a part stopped and reset before a single grant goes back, and every grant and the claim returned in reverse order |
| `src/tests/transmit.rs` | 3 | Frames out: padded to the wire minimum, sent whole, slots reclaimed once the part lets go, and a ring with no free slot says so |

Every `*_proofs` crate with a Cargo.lock runs in the flake checks
(`tools/nix/checks.nix`).
The libc under the mounted files is [libc_shim/](libc_shim/README.md).

## Limits

The part is a model after the Am79C970A data sheet and the pcnet of QEMU; no test
runs on a physical card.
