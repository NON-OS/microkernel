# capsule_driver_spi: release

This page covers the release target, the release evidence, the release
checklist, explicit non-goals today, and verification.

## Release target

The SPI bus under SPI-HID keyboards and touchpads (driver.spi_hid0).

## Release evidence

`spi_proofs` covers the clock divider (never above what was asked, refused
below what it reaches), the modes, the lock-step exchange against a
modelled core (order, stale frames, a silent or dead core), and the SPI
proof (a non-SPI, absent or dead capabilities register refused with no
write; chip select read back), the id list (exactly the kernel, 86 ids,
no LPSS I2C, UART or thermal function) and the DMA held in reset. `kernel_proofs` covers the flash guard and
the held table. Verification rows: every register offset and bit in [the contracts](contract.md),
the capabilities type values, and the 133 MHz input clock assumed are
recalled from the PCH datasheets' LPSS chapter, unverified.

## Release checklist

- driver.gpio0 admitting this driver to its EVENTS (F table), for the
  doorbell.
- Signed as a separate step and added to the features of an image.
- The register rows verified against a published Intel datasheet.

## Explicit non-goals today

No DMA, no interrupts, no chip selects but 0, no frames but 8 bits, no
more than one host, no AMD SPI (its FCH controller is the flash), and
never the flash of the firmware.

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/spi_proofs && cargo test --release)` and
`(cd userland/kernel_proofs && cargo test --release)`.
