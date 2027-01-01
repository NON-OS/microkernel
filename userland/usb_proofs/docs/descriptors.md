# usb_proofs: descriptors and interrupt reads

This page covers the proofs over the configuration descriptor, the report
descriptor and the interrupt reads of the USB HID driver.

## Configuration descriptor walk

The walk refuses a record whose bLength is 0 or 1 (the descriptor-walk loop
is an error, not a spin), refuses a record that runs past wTotalLength, and
refuses a wTotalLength below the 9-byte header or past the buffer. Every
wTotalLength from 0 to 0xFFFF is decided against one buffer without reading
past either, and bytes past wTotalLength are never walked. A cut endpoint
record is stepped over; a cut interface record ends the interface before it,
so its endpoints never bind to an earlier one.

Only a HID class interface binds, only through an interrupt IN endpoint
numbered 1 to 15, and only when one packet holds a whole report of its kind
(8 bytes for a boot keyboard, 3 for a boot mouse, 1 for an interface in
report protocol, whose report descriptor says the rest) and is no larger
than the 1024 bytes USB allows an interrupt endpoint. The HID descriptor
after an interface gives the length of its report descriptor. A boot interface
of no known protocol binds nothing, and the binding count stops at the cap
however many interfaces follow. Every HID interface is offered: a
the media key interface of keyboard is no longer dropped unread.

## Report descriptor walk

`report/`: the walk (HID 1.11, 6.2.2) reads short items and steps over long
ones, and refuses a descriptor whole when an item is cut, it passes 512
items, 8 nested collections, 4 pushed globals, 8 report IDs, a Report ID of
0, a size times count or a report past 2048 bits, or leaves a collection
open. A descriptor longer than one 512-byte read, or given shorter than its
length, is refused unread (`read_tests`). The layout keeps the first
keyboard (modifiers, key slots, and the Fn key of an Apple keyboard, which
`fn_tests` holds to its own report and collection), consumer and system control keys (Mute,
Volume Up and Down, Power), and pointer (five buttons, X, Y, wheel; tip and
in range for a pen or touchscreen) it finds, each under its report ID. An
interface binds only through the `device_for` of the driver: when the layout
names one of those and every input report fits one 8-byte read. A gamepad
or a UPS binds nothing; QEMU tablet, a report ID mouse, a touchscreen and
the media keys of a keyboard do. Reads through a layout never go past the report
and a short report is nothing. Real descriptors (the tablet of QEMU, the HID
appendix keyboard, a DragonRise gamepad, a UPS, a touchscreen) and 200,000
seeded hostile ones run through it.

## Interrupt reads

A read asks the controller driver for one packet but never more than its
8-byte report buffer; that limit is included from `capsule_driver_xhci`, which
refuses a longer read. `poll/`: an endpoint is asked only when due, as often
as the controller serves it (checked against `capsule_driver_xhci`
Interval rule for every speed and bInterval), every 8 ms once quiet for a
second, and at most 16 reports at a time; the loop sleeps on its inbox until
the next is due, 1 to 16 ms; the ports are rescanned 64 ms after the last
report and hub ports mid bring-up read every 10 ms. Each report goes to the
state of its own interface: the idle reports of a second keyboard release
nothing on the first, and a second mouse ends no drag.
