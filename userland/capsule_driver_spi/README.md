# capsule_driver_spi

Status: wired and signed. The kernel mirror (`src/hardware/spi_capsule`,
[Capsule.mk](Capsule.mk#L22 "CAPSULE_KERNEL_MIRROR")) embeds and spawns it under
`nonos-capsule-driver-spi`, after the I2C host
([`drivers_spi.rs:19-30`](../../src/userspace/init/spawn_plan/drivers_spi.rs#L19-L30 "I2C")). Its
trust set is in `nonos-data/trust/capsules`
([driver_spi.manifest.bin](../../nonos-data/trust/capsules/driver_spi.manifest.bin)); only the
`microkernel-driver-spi` build names it ([`Cargo.toml:934-939`](../../Cargo.toml#L934-L939 "microkernel")),
`microkernel-full-gui` does not, so no shipped image carries it. Its endpoint is held to
`driver.spi_hid0`, the HID-over-SPI driver above it, alone
([`src/services/registry/held_table.rs:49`](../../src/services/registry/held_table.rs#L49 "spi0")).

## Role

`driver.spi0` drives an Intel LPSS SPI host: the SSP-type SPI core beside the LPSS I2C
functions in the same blocks ([`ssp.rs:16`](src/facts/ssp.rs#L16 "SSP"),
[`lpss.rs:16`](src/facts/lpss.rs#L16 "LPSS")). It serves raw, full-duplex transfers to one client
([`main.rs:16-17`](src/main.rs#L16-L17 "client"),
[`exchange.rs:16-18`](src/core/exchange.rs#L16-L18 "duplex")). It is never the flash controller
of the firmware: the broker refuses a claim of that function or of a BAR in the flash window
([`firmware_flash.rs:16-21`](../../src/hardware/broker/firmware_flash.rs#L16-L21 "flash"),
[`firmware.rs:27-33`](../../src/hardware/broker/claim/firmware.rs#L27-L33 "is_flash_function"),
[`claim.rs:27-28`](../../src/hardware/broker/claim/claim.rs#L27-L28 "is_firmware")), answered EPERM
([`device_errno.rs:32`](../../src/syscall/microkernel/device_errno.rs#L32 "Firmware")).

```text
client --NSPI--> driver.spi0 --SSCR0/SSCR1/SSDR, chip select--> LPSS SPI core --> device
broker: claim of 00:1f.5, or of a window in the flash --> refused (EPERM)
```

## Parts

- [Contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [Release target, evidence, checklists and verification](docs/release.md)
