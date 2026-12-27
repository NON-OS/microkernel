# capsule_driver_spi: release

This page covers the release target, the release evidence, the release
checklist, explicit non-goals today, and verification.

## Release target

The SPI bus under SPI-HID keyboards and touchpads: its endpoint is held to driver.spi_hid0 alone
([Capsule.mk](../Capsule.mk#L4-L5 "driver"), [`src/services/registry/held_table.rs:50`](../../../src/services/registry/held_table.rs#L50 "driver.spi0")).

## Release evidence

`spi_proofs` covers the clock divider, never above what was asked and refused below what it reaches
([`settings_tests.rs:9-21`](../../spi_proofs/src/settings_tests.rs#L9-L21 "the_bit_clock_never_exceeds_what_was_asked")), the modes
([`settings_tests.rs:38`](../../spi_proofs/src/settings_tests.rs#L38 "the_four_modes_set_polarity_and_phase")), the lock-step exchange against a
modelled core: order, stale frames, a silent or dead core ([`exchange_tests.rs:2-4`](../../spi_proofs/src/exchange_tests.rs#L2-L4 "duplex")); the SPI
proof, a non-SPI capabilities register refused with no write and chip select read back
([`prove_tests.rs:2-6`](../../spi_proofs/src/prove_tests.rs#L2-L6 "SPI")); the id list, exactly the ids the kernel spawns for, 86 of them, no other
LPSS function ([`ids_tests.rs:2-4`](../../spi_proofs/src/ids_tests.rs#L2-L4 "LPSS"), [`ids_tests.rs:21`](../../spi_proofs/src/ids_tests.rs#L21 "taken")); and the DMA held in
reset ([`reset_tests.rs:13`](../../spi_proofs/src/reset_tests.rs#L13 "the_dma_engine_stays_in_reset")). `kernel_proofs` covers the flash guard
([`guard_tests.rs:8-30`](../../kernel_proofs/src/firmware_flash/guard_tests.rs#L8-L30 "the_flash_controller_is_known_by_its_place_not_its_id")) and the held table
([`spi_tests.rs:47`](../../kernel_proofs/src/ipc_held_tests/spi_tests.rs#L47 "only_the_spi_hid_driver_reaches_the_spi_host")). Every register offset and bit
in [the contracts](contract.md), the capabilities type values, and the 133 MHz input clock assumed are recalled from the LPSS
chapter of the PCH datasheets, unverified ([`lpss.rs:16-17`](../src/facts/lpss.rs#L16-L17 "LPSS"), [`lpss.rs:44`](../src/facts/lpss.rs#L44 "INPUT_CLOCK_HZ")).

## Release checklist

- driver.gpio0 admitting this driver to its EVENTS, for the doorbell ([`doorbell.rs:17-20`](../src/doorbell.rs#L17-L20 "OPEN")).
- Signed as a separate step. It is already in the `microkernel-driver-spi` feature set
  ([`Cargo.toml:932-937`](../../../Cargo.toml#L932-L937 "microkernel")).
- The register rows verified against a published Intel datasheet ([`ssp.rs:16-20`](../src/facts/ssp.rs#L16-L20 "SSP")).

## Explicit non-goals today

No DMA, no interrupts ([Capsule.mk](../Capsule.mk#L16-L17 "IPC")), no chip selects but 0, no frames but 8 bits
([`settings.rs:30`](../src/core/settings.rs#L30 "SSCR0")), no more than one host ([`main.rs:16-17`](../src/main.rs#L16-L17 "driver")), and never the flash of
the firmware ([`firmware_flash.rs:16`](../../../src/hardware/broker/firmware_flash.rs#L16 "firmware")).

## Verification

Static gate: `nonos-ci/run-static-checks.sh` ([`run-static-checks.sh:2`](../../../nonos-ci/run-static-checks.sh#L2 "Static")).
Proofs: `(cd userland/spi_proofs && cargo test --release)` and
`(cd userland/kernel_proofs && cargo test --release)` ([Cargo.toml](../../spi_proofs/Cargo.toml#L8 "spi_proofs"),
[Cargo.toml](../../kernel_proofs/Cargo.toml#L8 "kernel_proofs")).
