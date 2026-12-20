# capsule_driver_ixgbe: lifecycle, failures and the implemented surface

How `capsule_driver_ixgbe` starts, serves and fails, and what it implements today; part of [capsule_driver_ixgbe](../README.md).

## Runtime lifecycle

Discover, claim, enable bus mastering, map, take DMA grants, then bring the
part up stage by stage (`bring/stage.rs`):

1. stop the adapter and the PCIe master, then the double MAC reset and the
   EEPROM auto-read;
2. on the 82599, put back the AUTOC link mode found before the reset;
3. DRV_LOAD and no-snoop disable;
4. the address and filters;
5. HLREG0, RDRXCTL, FCTRL;
6. DMATXCTL.TE and the TX queue;
7. the RX queue, then RXCTRL.RXEN, inside the 82599 security-block hold.

Then serve IPC until the process ends.

## Failure model

No device: one line and `EXIT_ABSENT`. A failing step stands the part down,
gives back every grant, logs `ixgbe: <step>`, and the attempt is retried on
the shared bounded schedule; running out is `EXIT_GAVE_UP`. Link down and
RX empty are answers, not errors.

## Current implemented surface

Device table for 17 IDs over three MACs, polled RX/TX on advanced one-buffer
descriptors with 2048-byte buffers, CRC stripped, short frames padded, link
lines from LINKS (100 Mb/s to 10 Gb/s, and 2.5 and 5 Gb/s on the X550).
