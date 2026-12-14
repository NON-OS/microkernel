# nonos_spi_hid

`nonos_spi_hid` is HID over SPI, the protocol alone: input report headers and bodies, the device descriptor, and the SPI frames that carry them ([`lib.rs:16`](src/lib.rs#L16 "SPI")). It is pure and shared by `driver.spi_hid0` (`capsule_driver_spi_hid`) and `spi_hid_proofs` (their `Cargo.toml`). A header with the wrong version or sync byte, or naming a body longer than one transfer carries, is no report, and a body is taken only whole ([`input.rs:16`](src/input.rs#L16 "header")).

## How it works

- The device answers an interrupt with a 4-byte header, then a body of report type, content length and content id; the host writes output reports of the same body shape ([`facts.rs:18`](src/facts.rs#L18 "header")).
- Each SPI transaction starts with the opcode and 24-bit address the firmware `_DSM` names; the caller passes them in [`Params`](src/frame.rs#L26 "Params").
- [`descriptor`](src/descriptor.rs#L33 "descriptor") reads the 24-byte device descriptor: descriptor lengths, the most the device sends and takes, its ids.

## What it holds

| File | Holds |
|---|---|
| [`src/facts.rs`](src/facts.rs#L24 "HEADER_VERSION") | protocol constants: version 3, sync 0x5A, report types, lengths |
| [`src/input.rs`](src/input.rs#L30 "header") | input report header and body |
| [`src/descriptor.rs`](src/descriptor.rs#L22 "Descriptor") | the device descriptor |
| [`src/frame.rs`](src/frame.rs#L39 "write_frame") | write frame for an output report, read frames for header and body |

## Run it

```
cargo test --manifest-path userland/nonos_spi_hid/Cargo.toml
```

Run here on 2026-12-14: 0 tests in the crate itself; the properties are in `userland/spi_hid_proofs` (not run here).

## Limits

- Every protocol value is recalled from the Microsoft HID over SPI specification v1.0 and marked unverified in the code ([`facts.rs:16`](src/facts.rs#L16 "SPI")).
- Report descriptor parsing and HID usages are not here.
