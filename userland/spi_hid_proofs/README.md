# spi_hid_proofs

Host proofs for HID over SPI: the protocol core [`nonos_spi_hid`](../nonos_spi_hid/README.md) ([`Cargo.toml:16`](Cargo.toml#L16 "nonos_spi_hid")), and how [`capsule_driver_spi_hid`](../capsule_driver_spi_hid/README.md) reads the firmware serial-bus record and shapes a report for the shared HID poll. The driver files `retry.rs`, `shape.rs` and `acpi/` are mounted by `#[path]` ([`lib.rs:7`](src/lib.rs#L7 "retry"), [`userland/spi_hid_proofs/src/acpi/mod.rs:5`](src/acpi/mod.rs#L5 "acpi")). Reports, descriptors and frames are checked against values from the specification as recalled ([`Cargo.toml:6`](Cargo.toml#L6 "recalled")). No other crate depends on it; the flake runs it as `proofs-spi_hid_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it holds

| File | Role |
|---|---|
| [`record.rs`](src/record.rs#L2 "SERIAL") | a `SERIAL` reply: a touchpad on the SPI bus of the controller keyed `KEY`, its line pin 7 on GPIO controller `_UID` 2 |
| `*_tests.rs` | the tests below |

## What it proves

| Property | Test |
|---|---|
| A header is taken only with its version and sync byte, its body length in words; a body only whole; the descriptor only at its own length | [`input_tests.rs:15`](src/input_tests.rs#L15 "a_header_gives_its_body_length_in_words"), [`:27`](src/input_tests.rs#L27 "a_body_is_taken_whole_or_not_at_all"), [`:36`](src/input_tests.rs#L36 "the_device_descriptor_says_its_own_length") |
| A write is its head then the report; a read asks for exactly its length | [`frame_tests.rs:11`](src/frame_tests.rs#L11 "a_write_is_its_head_then_the_report"), [`:20`](src/frame_tests.rs#L20 "a_read_asks_for_exactly_its_length_after_the_head") |
| A body longer than a transfer is no report; a device that never answers is asked less often after `BRING_UP_TRIES`, and never given up | [`bound_tests.rs:18`](src/bound_tests.rs#L18 "a_body_longer_than_a_transfer_is_no_report"), [`:28`](src/bound_tests.rs#L28 "a_device_that_never_answers_is_asked_less_often_and_never_given_up") |
| The `SERIAL` reply reads through its strings; every cut of it, and a string past the end, is no record | [`serial_tests.rs:9`](src/serial_tests.rs#L9 "a_whole_record_reads_through_its_strings"), [`:41`](src/serial_tests.rs#L41 "every_cut_of_a_reply_is_no_record"), [`:50`](src/serial_tests.rs#L50 "a_string_running_past_the_end_is_no_record") |
| A record is run over spi0 only as spi0 can drive it; another bus or wiring is refused | [`pick_tests.rs:14`](src/pick_tests.rs#L14 "a_touchpad_on_spi0s_bus_is_run_as_the_firmware_says"), [`:23`](src/pick_tests.rs#L23 "another_bus_or_no_hid_facts_is_not_this_drivers"), [`:31`](src/pick_tests.rs#L31 "a_wiring_spi0_does_not_drive_is_refused") |
| A report is laid out as the shared poll reads an I2C frame, id after length when numbered; one that does not fit is dropped | [`shape_tests.rs:7`](src/shape_tests.rs#L7 "a_numbered_report_carries_its_id_after_the_length"), [`:21`](src/shape_tests.rs#L21 "a_report_that_does_not_fit_is_dropped") |

## Run it

```sh
cargo test --manifest-path userland/spi_hid_proofs/Cargo.toml
```

Run on 2026-12-14: 19 passed, 0 failed.

## Limits

- The specification values are recalled, not checked against the document, and no SPI device is exercised.
- The `SERIAL` record is built here as the firmware lays it out, not read from a machine.
