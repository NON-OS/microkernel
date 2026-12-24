# usb_proofs: reports, hubs and hostile devices

This page covers the proofs over boot keyboard, mouse and absolute pointer
reports, unplug and the service wire, hub ports and hostile devices, and what
the proofs changed in the driver.

## Boot keyboard reports

A report presses exactly the keys it names that were up and releases exactly
the keys it no longer names, presses first in slot order and releases in held
order. A usage named in several slots is one key. Only usages the HID
keyboard page gives a key (0x04 to 0xA4 and 0xB0 to 0xDD) make events; empty
slots, reserved usages and the modifier usages 0xE0 to 0xE7 do not, checked
over all 256 values. A rollover report (an error code 0x01 to 0x03 in any
slot) makes no event and keeps the held keys held, with its modifier byte
still taken. A report that is not exactly eight bytes changes nothing.

## Boot mouse and absolute pointer reports

Every motion and wheel byte is sign extended. A mouse report under three
bytes is nothing; bytes past the wheel are never read. Only the five mouse
button bits, or the buttons a layout declares, are buttons, and every pair
of button bytes makes events for exactly the bits that changed, numbered
from 1, in the direction they went. Every absolute position is clamped to
its logical range and scaled onto 0 to 0x7FFF, the range the input router
scales onto the screen, and the divisor of the router is pinned to that number.

A touchscreen or pen, a pointer that names a tip or in-range bit, lets its
contact up once no report has come for 300 ms, as when its lift report is
lost, and not a tick sooner; one still touching stays down, a late lift posts
no second up, and QEMU's tablet, which reports only on change, never times
out ([`lost_lift_tests.rs`](../src/report/lost_lift_tests.rs), fuzzed as
[`usb_hid_digitizer`](../fuzz/README.md)).

## Unplug, retention and the service wire

A device that leaves, or a hub above it, releases every key with the code
it went down with and every button, and its repeat ends. A keyboard or
pointer holds no event log (C8): every key typed is posted once down and
once up and nothing of it kept. No op feeds a report in or reads a key back
out; every frame a client can send is decoded or refused with a whole reply
(`request/`).

## Hub ports

`hub/`, `enumerate/hub_flap_tests`: a device on a hub port is debounced
100 ms, reset (read no sooner than 10 ms after the request, failed at
800 ms), given 10 ms to recover, then addressed, every wait a deadline
looked at by the loop, never a sleep; the ports of a new hub wait for their
power to be good the same way; a port is tried three times a minute however
often it reconnects. A hub flapping all fifteen ports for a minute never
holds the loop.

## Hostile device fuzz and named edges

A seeded xorshift generator plays a hostile device for 200,000 rounds each:
structured and arbitrary configuration descriptors, a keyboard report stream,
and mouse and tablet reports. Nothing may panic. Every walk must agree with a
second statement of the binding rules written in the test from the USB and
HID specifications. Every key event must name a defined key, press only a key
that is up and release only one that is down, and the keys down must equal
the keys the last whole report named. Motion, position and button events stay
inside their defined ranges. `boundary/` lists each edge by name with the
one outcome its rule allows.

Every rule above, and on [the descriptor page](descriptors.md), was checked by breaking it in the driver source: each break
fails at least one test here.

## What changed in the driver

The report descriptor parser (`descriptors/report/`), the layout decode
(`hid/report/`), per-interface state (`hid/device.rs`), unplug release, the
stepped hub bring-up (`hub/bringup.rs`, `stage.rs`, `budget.rs`) and the
poll pace (`orchestrator/poll/pace.rs`, `period.rs`, `rescan.rs`) are new;
the key and mouse event queues and the feed and poll ops are gone, and
`hid/tablet_report.rs`, the tablet layout of QEMU taken for every non-boot
interface, is replaced by the report descriptor.

The report decodes moved out of the feeds into pure files
(`hid/keyboard/boot_report.rs`, `key_changes.rs`, `is_error_code.rs`,
`hid/mouse_report.rs`, `hid/button_changes.rs`,
`descriptors/packet_size.rs`, `orchestrator/poll/read_len.rs`). The proofs
found and the driver now fixes: an endpoint after a cut interface record
bound to the interface before it; endpoint 0 and packet sizes of 0, too small
for a report, or past 1024 were bound; a usage in two slots pressed twice; a
rollover report released every held key and the next report typed them
again; reserved and modifier usages were posted as keys; a short interrupt
report was zero padded and released every held key; absolute positions
above 0x7FFF passed through; and a read asked for the whole packet, which the
controller driver refuses past 8 bytes, so larger endpoints were never read.
