# capsule_driver_spi_hid: release

This page covers the release target, the release evidence, the release
checklist, explicit non-goals today, and verification.

## Release target

```text
driver.spi_hid0 -> kernel input ring -> input_router -> compositor / apps
```

## Release evidence

`spi_hid_proofs` covers the SERIAL record (every field, unknowns, every
truncation, a string past the end) and the refusal of each wiring spi0
cannot drive. It also covers the report laid out for the shared poll, and
the protocol core. `kernel_proofs` covers the held table and the spawn.
`i2c_hid_proofs` covers the feature report logic both drivers share, over
a modelled port. Verification rows: the HID-over-SPI values in
`nonos_spi_hid` (the feature request and response types among them), the
_DSM flags' multi-SPI bits (15:14), and reading with no dummy byte after
the address.

## Release checklist

- The held table admits it to capsule_acpi.
- driver.gpio0 admits driver.spi0 to its EVENTS (F table).
- Signed as a separate step and added to the features of an image.
- On a machine with an SPI touchpad: the descriptors read, reports move
  the pointer, and the line rings.

## Explicit non-goals today

No output reports but descriptor and feature requests, no fragmented
reports, and no multi-SPI. Touches become pointer motion,
scroll and taps in the shared HID code, as on I2C; moving that into the
input router is that of G.

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/spi_hid_proofs && cargo test --release)` and
`(cd userland/kernel_proofs && cargo test --release)`.
