# acpi_aml_proofs fuzz

cargo-fuzz targets for the kernel AML resource extractor, the bounded reader that finds the I2C hosts and HID devices the firmware declares, mounted by [acpi_aml_proofs](../README.md) ([`Cargo.toml:33`](Cargo.toml#L33 "acpi_aml_proofs")). The broker registers devices and windows from what it reads ([`register.rs:44`](../../../src/hardware/broker/acpi_i2c/register.rs#L44 "device_record")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`aml_devices`](fuzz_targets/aml_devices.rs#L30 "parse_hid_devices") | Any bytes as an AML block: the HID device, platform host, PCI host and controller searches never panic, and every slave address fits seven bits. | nightly ([list](../../../fuzz/targets.json)) |
| [`crs`](fuzz_targets/crs.rs#L30 "parse_crs") | Any bytes as a `_CRS` value: the touchpad and controller readers never panic, a slave address fits seven bits, and a Memory32Fixed window has a base that is not zero and fits 32 bits. | nightly ([list](../../../fuzz/targets.json)) |
| [`aml_power`](fuzz_targets/aml_power.rs#L29 "find_sleep_package") | Any bytes as AML blocks: the sleep package, power device and thermal zone readers never panic, a sleep type fits three bits, no state past S5 is found, and the readers over many blocks agree with the one-block readers. | nightly ([list](../../../fuzz/targets.json)) |
| [`aml_hid`](fuzz_targets/aml_hid.rs#L42 "device_scopes") | Any bytes as an AML block: the device scan's `_HID` and `_CRS` readers never panic, each `_HID` is an expanded EISAID or a string with no gap, and each `_CRS` lies inside its device, each device inside the block. | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The targets do not run the firmware-facing `enumerate` and `tables` modules, which this crate omits; they read the bytes those modules hand over.
- The device-tree and `_DSM` readers are held by the host tests of the crate, not here.

## Run it

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins.

```sh
cd userland/acpi_aml_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run aml_devices
cargo +nightly-2026-01-16 fuzz run crs
cargo +nightly-2026-01-16 fuzz run aml_power
cargo +nightly-2026-01-16 fuzz run aml_hid
```
