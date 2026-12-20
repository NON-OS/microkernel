# capsule_driver_spi_hid

Status: wired and signed. The kernel mirror (`src/hardware/spi_hid_capsule`)
embeds and spawns it under `nonos-capsule-driver-spi-hid`, after
`driver.spi0`. Its trust set is in `nonos-data/trust/capsules`;
`microkernel-full-gui` does not name it, so no shipped image carries it. It
cannot read the record of the firmware until the held table admits it to
capsule_acpi; until then it says so and leaves.

## Role

`driver.spi_hid0` is HID over SPI: a touchpad or keyboard on the bus of
the SPI host `driver.spi0` drives, as the firmware serial-bus record
names it. It fetches the device reports through spi0 and posts them to
the kernel input ring with `MkInputEventPost`, decoded by the same code as
HID over I2C (`capsule_driver_i2c_hid` report descriptor parser, poll,
gesture and publish files, mounted). Only how a report is fetched is its
own.

```text
driver.spi_hid0 -- MkInputEventPost --> kernel input ring --> input_router
   |          |
   | NSPI     | SERIAL (op 9)
   v          v
driver.spi0  capsule_acpi
   | gpio0 EVENTS, under spi0 key
   v
driver.gpio0
```

## Parts

- [Contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [Release target, evidence, checklists and verification](docs/release.md)
