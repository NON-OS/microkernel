# cdc_ecm_proofs

Host proofs for the USB CDC-ECM Ethernet driver, [`capsule_driver_cdc_ecm`](../capsule_driver_cdc_ecm/README.md). The shipped `ecm` module runs here through `#[path]`, binding the scripted device that [`usbnet_proofs`](../usbnet_proofs) gives with the descriptors of QEMU `usb-net`, and moving frames through it ([`Cargo.toml:6`](Cargo.toml#L6 "usb-net"), [`src/lib.rs:6`](src/lib.rs#L6 "capsule_driver_cdc_ecm")). USB network drivers are described in [USB Ethernet](../../docs/drivers/ethernet/usb-net.md). 24 tests pass.

## What it holds

| Path | Holds |
|---|---|
| [`src/device.rs`](src/device.rs) | the scripted device, with the interfaces another driver holds and each hold asked for ([`device.rs:18`](src/device.rs#L18 "HELD")) |
| [`src/qemu.rs`](src/qemu.rs) | the QEMU `usb-net` device |
| [`fuzz/`](fuzz/fuzz_targets) | three targets: notices, notices against a model, receive |

The `fuzzing` feature makes the scripted device public for the fuzz targets ([`Cargo.toml:18`](Cargo.toml#L18 "fuzzing")).

## What it proves

| File | Property |
|---|---|
| [`bind_tests.rs`](src/bind_tests.rs), [`function_tests.rs`](src/function_tests.rs) | the ECM function is found and RNDIS is not taken for it; QEMU `usb-net` binds in configuration 1; a union must be mastered by its interface and name a data one ([`function_tests.rs:17`](src/function_tests.rs#L17 "a_union_must_be_mastered_by_its_interface_and_name_a_data_one")) |
| [`hold_tests.rs`](src/hold_tests.rs) | both interfaces are held before the configuration is set; one another driver holds is never taken ([`hold_tests.rs:19`](src/hold_tests.rs#L19 "an_interface_another_driver_holds_is_never_taken_over")) |
| [`address_tests.rs`](src/address_tests.rs) | the address on the wire is drawn and the filter opened for it; a blank MAC string still binds ([`address_tests.rs:24`](src/address_tests.rs#L24 "the_address_on_the_wire_is_drawn_and_the_filter_opened_for_it")) |
| [`frame_tests.rs`](src/frame_tests.rs), [`receive_tests.rs`](src/receive_tests.rs) | a frame filling its last packet gets one byte more; runts are dropped; a stall is cleared on both sides ([`frame_tests.rs:13`](src/frame_tests.rs#L13 "a_frame_filling_its_last_packet_gets_one_byte_more")) |
| [`notice_tests.rs`](src/notice_tests.rs) | each notification is held to its kind; the link follows notifications and bad ones are counted ([`notice_tests.rs:40`](src/notice_tests.rs#L40 "the_link_follows_its_notifications_and_bad_ones_are_counted")) |
| [`hostile_tests.rs`](src/hostile_tests.rs), [`config_fuzz_tests.rs`](src/config_fuzz_tests.rs) | random bulk-ins come up whole or not at all; frames of any length never panic; mutated configurations never panic ([`hostile_tests.rs:34`](src/hostile_tests.rs#L34 "random_bulk_ins_come_up_whole_or_not_at_all")) |

## Run it

```sh
cargo test --manifest-path userland/cdc_ecm_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-cdc_ecm_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 24 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- The device is QEMU `usb-net` descriptors plus scripts; no physical adapter is exercised.
- The USB network capsules are not in the default build, per [the USB page](../../docs/drivers/usb/README.md).
