# capsule_driver_spi

Status: wired and signed. The kernel mirror (`src/hardware/spi_capsule`)
embeds and spawns it under `nonos-capsule-driver-spi`, after the I2C host.
Its trust set is in `nonos-data/trust/capsules`; `microkernel-full-gui` does
not name it, so no shipped image carries it. Its endpoint is held to
`driver.spi_hid0`, the HID-over-SPI driver above it, alone.

## Role

`driver.spi0` drives an Intel LPSS SPI host: the SSP-type SPI core beside
the LPSS I2C functions in the same blocks. It serves raw, full-duplex
transfers to one client. It is never the flash controller of the firmware.

```text
client --NSPI--> driver.spi0 --SSCR0/SSCR1/SSDR, chip select--> LPSS SPI core --> device
broker: claim of 00:1f.5, or of a window in the flash --> refused (EPERM)
```

## Parts

- [Contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [Release target, evidence, checklists and verification](docs/release.md)
