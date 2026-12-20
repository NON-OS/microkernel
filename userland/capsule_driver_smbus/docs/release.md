# capsule_driver_smbus: release

This page gives the release target of the driver, its evidence and its checklist, and the checklist for real hardware bring-up.

## Release target

The SMBus host on Intel machines, for SPD, sensors and SMBus touchpads.

## Release evidence

`smbus_proofs` on the host. No boot yet.

## Release checklist

- Signed as a separate step and added to the features of the image.
- The held table opened to the first driver above it.
- A QEMU q35 boot (ICH9 SMBus, 8086:2930, with SPD EEPROMs at 0x50 to 0x57)
  logging the SPD line.

## Real hardware bring-up checklist

- An Intel laptop or desktop logs its DIMMs' byte 2 (on DDR3 and DDR4 the
  DRAM type, 0x0b and 0x0c; on DDR5 the SPD hub revision).
- A transfer to an empty address answers -6, not a timeout.
