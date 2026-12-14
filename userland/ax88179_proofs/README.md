# ax88179_proofs

Host proofs for the ASIX AX88179 USB Ethernet driver. The shipped `ax` module of [`capsule_driver_ax88179`](../capsule_driver_ax88179) runs here through `#[path]`, binding a scripted AX88179 (its descriptors and vendor register answers) and moving frames through it, held to a model of the vendor requests its bring-up must send ([`Cargo.toml:4`](Cargo.toml#L4 "AX88179"), [`src/lib.rs:6`](src/lib.rs#L6 "capsule_driver_ax88179")). The USB plumbing comes from [`usbnet_proofs`](../usbnet_proofs) as `nonos_usbnet` ([`Cargo.toml:23`](Cargo.toml#L23 "nonos_usbnet")). The driver is described in [USB Ethernet](../../docs/drivers/ethernet/usb-net.md). 33 tests pass.

## What it holds

| File | Holds |
|---|---|
| [`src/chip.rs`](src/chip.rs) | the scripted chip: PHY registers, FIFO word and the rest of its answers |
| [`src/harness.rs`](src/harness.rs) | the chip behind `MockBus`, the claim table and clock of the host, a chip bound |
| [`src/model.rs`](src/model.rs), [`src/seen.rs`](src/seen.rs) | the vendor requests the bring-up must send, and the calls read back as requests |
| [`src/rx_model.rs`](src/rx_model.rs), [`src/aggregate.rs`](src/aggregate.rs) | an independent parse of the receive aggregate, and a builder of aggregates |
| [`fuzz/`](fuzz/fuzz_targets) | three fuzz targets: receive, status, status against its model |

The `fuzzing` feature makes the chip, the bound driver and the receive model public for the fuzz targets ([`Cargo.toml:20`](Cargo.toml#L20 "fuzzing")).

## What it proves

| File | Property |
|---|---|
| [`ids_tests.rs`](src/ids_tests.rs), [`bind_tests.rs`](src/bind_tests.rs) | every listed device binds and no other; an interface another driver holds is never taken; a device offering NCM is left to the class driver ([`bind_tests.rs:53`](src/bind_tests.rs#L53 "a_device_that_offers_ncm_is_left_to_the_class_driver")) |
| [`init_tests.rs`](src/init_tests.rs) | the bring-up is the model, in order; the factory address is never read; a refused write stops the bind by name ([`init_tests.rs:16`](src/init_tests.rs#L16 "the_bring_up_is_the_models_in_order")) |
| [`link_tests.rs`](src/link_tests.rs) | the link is down until the PHY reports one; the medium follows speed and duplex; a stuck FIFO costs bounded restarts ([`link_tests.rs:56`](src/link_tests.rs#L56 "a_fifo_that_never_drains_costs_restarts_rounds_and_no_more")) |
| [`status_tests.rs`](src/status_tests.rs) | a status report is eight bytes and bit 16 is the link; a PHY that will not answer fails the look ([`status_tests.rs:16`](src/status_tests.rs#L16 "a_report_is_eight_bytes_and_bit_16_is_the_link")) |
| [`rx_tests.rs`](src/rx_tests.rs) | an aggregate comes up frame by frame in order; marked short and long frames are counted and let go ([`rx_tests.rs:14`](src/rx_tests.rs#L14 "an_aggregate_comes_up_frame_by_frame_in_order")) |
| [`hostile_rx_tests.rs`](src/hostile_rx_tests.rs) | a trailer naming bytes that never came drops the transfer; no transfer gives more than `SPANS_MAX` frames ([`hostile_rx_tests.rs:47`](src/hostile_rx_tests.rs#L47 "no_transfer_gives_more_than_spans_max_frames")) |
| [`fuzz_rx_tests.rs`](src/fuzz_rx_tests.rs) | random transfers parse as the model and through the driver hand up only their own bytes ([`fuzz_rx_tests.rs:32`](src/fuzz_rx_tests.rs#L32 "random_transfers_through_the_driver_hand_up_only_their_own_bytes")) |
| [`tx_tests.rs`](src/tx_tests.rs) | the header is the length then the padding mark; a transfer never ends on a packet boundary; a bad length is refused before the bus ([`tx_tests.rs:19`](src/tx_tests.rs#L19 "a_transfer_never_ends_on_a_packet_boundary")) |

## Run it

```sh
cargo test --manifest-path userland/ax88179_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-ax88179_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 33 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- The chip is scripted from the behaviour of the Linux driver, not from silicon; no adapter is exercised.
- The driver is not in the Standard image; it builds only in its own profile ([`usb-net.md`](../../docs/drivers/ethernet/usb-net.md)).
