# capsule_driver_cdc_acm: release

This page gives the release target of the driver, its evidence and its checklist, and the checklist for real hardware bring-up.

## Release target

USB serial consoles (boards that speak CDC ACM, debug adapters) and USB
modems' AT ports, from the terminal.

## Release evidence

`cdc_acm_proofs` covers the function finding, line coding and requests,
SERIAL_STATE and the state a client reads, the holder, the read buffer and
the NACM framing. The held-table proofs in `kernel_proofs`. No boot yet.

## Release checklist

- Signed as a separate step and added to the features of an image.
- A boot with a board that enumerates as ACM. QEMU `usb-serial` is an
  FTDI chip, not ACM (as recalled, unverified), so it is no test of this.

## Real hardware bring-up checklist

- A microcontroller board as ACM: bytes both ways at 115200 and at 1 Mbit/s.
- The AT port of a USB modem: `AT` answered `OK`, DCD seen when a call connects.
- Unplugging while held: the holder sees -19, replugging binds again.
