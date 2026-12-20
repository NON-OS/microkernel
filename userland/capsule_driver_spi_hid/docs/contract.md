# capsule_driver_spi_hid: contracts and lifecycle

This page covers the microkernel contract, the interface contract, the wire
format, authority, privacy and persistence, the runtime lifecycle, the
failure model, state ownership, operating rules, and the current implemented
surface.

## Microkernel contract

`CAPSULE_REQUIRED_CAPS = 0x200018`: IPC, Memory, InputSource.
`CAPSULE_OPTIONAL_CAPS = 0x100`: Debug, in a serial-debug build only. No
hardware capability of any kind: spi0 holds the host. It finds spi0 and
capsule_acpi with `MkServiceLookup`, calls them with `MkIpcCall`, and
never calls `MkIpcRecv`: no capsule may send to it (held `KERNEL_ONLY`),
and it serves nothing.

## Interface contract

None served. It is a client of two wires:

- `driver.spi0`, NSPI: OPEN (its key back), TRANSFER, DOORBELL (op 5, the
  the GpioInt of the device as `_UID` and pin).
- capsule_acpi, SERIAL (op 9, F 65): `[9, index u32]`, one serial-bus
  record per index, with the SPI connection and the HID-over-SPI _DSM
  facts.

## Wire format

To the device, HID over SPI v1.0 as recalled (`nonos_spi_hid`): every
transaction starts with the firmware opcode and a 24-bit big-endian
address. An input report is its 4-byte header read at the input header
address, then its body at the input body address. A request is written
at the output address.

## Authority

It may ask spi0 for transfers to its one device and post input events.
It cannot claim, map or bind anything, and reaches no other device.

## Privacy and persistence

Reports are decoded and posted as they come and kept no longer. Nothing
is written anywhere; its console says only bring-up lines.

## Runtime lifecycle

Spawned after spi0. It opens spi0 and learns the host of the key spi0 goes by,
then asks the records of capsule_acpi, index by index, for one that is HID over
SPI on the bus of that key. With none, it says why and exits `EXIT_ABSENT` (2),
and spi0 sees its holder go. With one, it asks the device for its device
descriptor, then its report descriptor, and parses them. Then it reads
reports when the line rang of the device, by timer until the line has rung
once, and always by timer where the firmware named no GpioInt.

## Failure model

A record it cannot drive is refused, never driven wrong:
- anything but 8-bit frames;
- three-wire, a chip select other than 0, or one active high;
- dual or quad SPI, a phase or polarity past 1, or no speed;
- a missing input header, body or output address, or opcode.

A header without its sync byte is no report. A fragment is read and let
go. A header naming a body larger than one spi0 transfer (4000 bytes,
the frame head included) is no report, refused before any buffer is
made for it. A device that answers no descriptor is asked again every
half second, 20 times in a row at most (ten seconds); then the driver
says `device never ready, given up` and exits `EXIT_GAVE_UP` (6). A reset
the device announces sends it back through bring-up, its tries afresh.

## State ownership

The device descriptors and parsed layouts, and the shared HID driver
state. The link (spi0 port and the facts of the firmware) is set once.

## Operating rules

- Do not post anything that was not decoded from the report of the device.
- Do not reach any device but the one the firmware names on the bus of spi0.
- Do not change the shared HID code here; change it in i2c_hid.

## Current implemented surface

Setup, bring-up, report reads, the doorbell, and the shared decode and
posting. A precision pad input mode and surface and button switches are
set after bring-up by the feature report logic of i2c_hid, run over SPI
get-feature and set-feature requests.
