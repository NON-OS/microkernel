# capsule_driver_smbus: the contracts

This page gives the microkernel contract of the driver, the interface it offers, and the authority it holds.

## Microkernel contract

- `MkDeviceList` finds an Intel function of class 0Ch subclass 05h whose
  BAR4 (SMBA) is an I/O range of at least 16 ports. The iSMT hosts of Atom
  servers share the class but have no I/O BAR, so they are left out.
- `MkDeviceClaim` claims it. `MkPciConfigRead` checks that firmware left I/O
  decode on (the broker writes no Command bit for ports) and reads HOSTC,
  one byte.
- `MkPciConfigWrite`, in its masked form, sets the host of HOSTC enable and
  clears its I2C mode, the two bits
  `src/hardware/broker/pci/quirk_bits/writable.rs` allows; a bring-up that
  fails after that writes the two bits back as firmware left them.
- `MkPioGrant` grants BAR4; every `in` and `out` is `MkPioRead` or
  `MkPioWrite`.
- `MkIpcRecvFrom` serves `service:4244:driver.smbus0`; `MkIpcReply` answers.

## Interface contract

NSMB, version 1: driver.hda0 20-byte header layout (its codec files are
mounted) under the magic `NSMB`.

- `HEALTHCHECK` (1): 0.
- `INFO` (2): u16 vendor, u16 device, u16 ports, u16 reserved.
- `TRANSFER` (3): u8 address (7-bit), u8 flags (bit 0 read), u8 kind
  (0 quick, 1 byte, 2 byte data, 3 word data, 4 block), u8 command, u8
  length, then the bytes a write carries (1 for byte data, 2 low first for
  word data, 1 to 32 for a block). The data of the reply is a length byte and the
  bytes a read returned.

Errors, as negative errno values: -6 no device acknowledged, -5 the
host failed, -11 arbitration lost, -16 host busy, -71 a block length outside
1 to 32, -95 block transfers on a host older than ICH4, -110 timed out (the
transaction is killed), -22 a malformed request.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x118018`: IPC, Memory, DeviceEnum, Driver, Pio.
`CAPSULE_OPTIONAL_CAPS = 0x100`: Debug, in a serial-debug build only. No
Mmio, Irq or Dma: the host is polled and moves every byte through its
registers.
