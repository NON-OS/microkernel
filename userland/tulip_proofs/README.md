# tulip_proofs

Host proofs for the DEC 21140/21143 (tulip) network driver ([capsule_driver_tulip](../capsule_driver_tulip/README.md)). Every driver file is the shipping source, mounted by path; only the longword window under `regs` is replaced, by a register-level model that answers each access as the 21x4x manuals and the QEMU tulip describe ([`lib.rs`](src/lib.rs#L17 "proofs")). Every device DMA is confined to the grants a test made; one outside them panics, as a remapping unit fault would ([`memory.rs`](src/model/memory.rs#L17 "addresses")). Libc calls go to the [shim](libc_shim/README.md). It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/capsule_driver_tulip` (18 files) | [`lib.rs:22`](src/lib.rs#L22 "constants"), [`lib.rs:24`](src/lib.rs#L24 "discover"), [`lib.rs:28`](src/lib.rs#L28 "protocol") and 15 more |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "proofs") | Mounts the driver files and declares the model, window and tests |
| [`mod.rs`](src/init/mod.rs#L17 "driver"), [`mod.rs`](src/setup/mod.rs#L17 "command") | The bring-up files named so tests can drive the whole sequence or one piece; live state, the grant rule and command bits |
| [`mod.rs`](src/regs/mod.rs#L17 "driver"), [`mmio.rs`](src/regs/mmio.rs#L17 "answered") | The driver CSR code over the model window, answered by the part of the test thread |
| [`mod.rs`](src/model/mod.rs#L17 "register"), [`part.rs`](src/model/part.rs#L17 "registers"), [`csr.rs`](src/model/csr.rs#L17 "tulip_write") | The 21140A and 21143 model: the CSR file eight bytes apart, software reset, CSR6 starting and stopping each process; a write to any other CSR is a fault |
| [`rx.rs`](src/model/rx.rs#L17 "receive"), [`tx.rs`](src/model/tx.rs#L17 "descriptor"), [`setup_frame.rs`](src/model/setup_frame.rs#L17 "addresses") | Receive and transmit processes walking their rings to end-of-ring, and the 192-byte setup frame loading the perfect filter |
| [`memory.rs`](src/model/memory.rs#L17 "addresses"), [`memory.rs`](src/bench/memory.rs#L17 "standing") | 32-bit bus addresses inside granted regions only |

## What it proves

- [`bring_up.rs`](src/tests/bring_up.rs#L17 "brought") (3 tests): a good part comes up with the rings the manuals lay out, the perfect filter holding only the drawn address and broadcast, and promiscuous mode off
- [`command.rs`](src/tests/command.rs#L17 "silenced") (2 tests): Bus Master, memory decode and INTx disable go in one command write under the claim epoch; a refusal gives the claim back
- [`grants.rs`](src/tests/grants.rs#L17 "direction"), [`pure_ids.rs`](src/tests/pure_ids.rs#L17 "functions") (6 tests): every grant is below 4 GiB and narrowed by direction where the broker knows the bits; only the listed functions are taken
- [`receive.rs`](src/tests/receive.rs#L17 "broadcast"), [`receive_full.rs`](src/tests/receive_full.rs#L17 "receive") (4 tests): the FCS is cut, only the drawn address and broadcast pass, a bad frame frees its slot, and a full ring fills again after a poll demand
- [`transmit.rs`](src/tests/transmit.rs#L17 "reclaimed") (3 tests): frames are padded to the wire minimum and sent whole, slots come back once the part lets go, and the walk wraps at end-of-ring
- [`batch.rs`](src/tests/batch.rs#L17 "OP_RX_BATCH") (2 tests): `OP_RX_BATCH` bodies carry a count then each frame behind its length, at most `BATCH_MAX_FRAMES`
- [`refusals.rs`](src/tests/refusals.rs#L17 "driver") (4 tests): a failing part leaves an error naming the step, the part stopped and reset before any grant goes back, and every grant and the claim returned in reverse order
- [`pure.rs`](src/tests/pure.rs#L17 "layouts") (4 tests): the descriptor and setup-frame layouts match the manuals

## Run it

```sh
cargo test --manifest-path userland/tulip_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 28 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- The part is a model from the manuals and QEMU; no test here runs on a 21x4x card, and the capsule README says what has run on hardware.
- The driver source holds no SROM, MII or interrupt code, so link negotiation and interrupt delivery are neither proved nor modelled here; the tests drive the rings by poll demand.
