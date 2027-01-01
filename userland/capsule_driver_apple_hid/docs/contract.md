# capsule_driver_apple_hid: contracts and lifecycle

This page covers the microkernel contract, the interface contract, the wire
format, authority, privacy and persistence, the runtime lifecycle, the
failure model, state ownership, operating rules, and the current implemented
surface.

## Microkernel contract

`CAPSULE_REQUIRED_CAPS = 0x200018`: IPC, Memory, InputSource.
`CAPSULE_OPTIONAL_CAPS = 0x100`: Debug, in a serial-debug build only. No
hardware capability of any kind: the kernel runs the transport. It takes
records with `MkAppleHidRead` and posts keys and pointer events with
`MkInputEventPost`. It
never calls `MkIpcRecv`: no capsule may send to it (held `KERNEL_ONLY`),
and it serves nothing.

## Interface contract

None served. It asks `policy` for the keyboard layout, as every keyboard
driver does.

## Wire format

One record a read: the kind (1 a descriptor, 2 a report, 4 a feature report
the kernel asked for), the interface, the length le16, the sequence le32, then the bytes. A record whose length is not
that of its bytes, or of another kind, is refused.

## Authority

`MkAppleHidRead` answers the owner of `driver.apple_hid0` alone, with
`InputSource` besides. The driver cannot claim, map or bind anything, and
cannot send anything to the keyboard or the trackpad.

## Privacy and persistence

Every key typed on the Mac passes here. A report is decoded and posted as it
comes and kept no longer, but for the time of the last key typed, in memory,
and nothing is written anywhere. The console hears
that the transport is up or down, whether the trackpad is read, counts of what was refused, and an errno:
never a key, a touch, a report or when one came.

## Runtime lifecycle

Spawned where the device tree of the machine describes MTP. It never exits
but where its heap cannot be had: with MTP down it looks again
every 500 ms.

## Failure model

Whatever leaves the driver unsure of which keys are down releases all of
them: a record missing from the sequence, a record or a report that cannot be
read, a read that fails, the relay closing, and a new descriptor for the
interface. A key still held then goes down again with the next report of it.
The click of the trackpad comes up with them. A bad report of the trackpad
releases that click alone.

## State ownership

The layout of each interface with the keys held on it, the sequence of the
last record, the buttons held as a mouse, the surface of the trackpad with the
gesture under way, and
the counts. The relay and MTP are of the kernel.

## Operating rules

- Do not print anything of a report, its length and time included.
- Do not change the shared key code here; change it in
  `capsule_driver_usb_hid`, and the gesture engine in
  `capsule_driver_i2c_hid`.

## Current implemented surface

The keys and media keys of each interface whose descriptor lays them out in
slots, with modifiers, layouts and repeat, and what the Fn key makes of
others. The trackpad as a mouse, moves and buttons, and
once the kernel has its surface its fingers: moves, the click, the right button as a
press of two fingers, taps and a two-finger scroll, palms left out.
