# capsule_driver_usb_hid: lifecycle and failures

This page covers how the capsule starts, runs and stops, how it fails and what
it implements today.

## Runtime lifecycle

The capsule initializes its heap, looks up `driver.xhci0`, and enumerates the
root ports through it: Enable Slot and Address Device, the configuration
descriptor (up to 512 bytes), SET_CONFIGURATION, then for each HID interface
it can read, SET_PROTOCOL(boot) for a boot interface, or the report
descriptor for any other and for a boot interface that refuses it, and a
transfer ring for its interrupt endpoint. A
device it binds nothing on has its slot given back. It then loops
(`userland/capsule_driver_usb_hid/src/orchestrator/poll/run.rs`): read each endpoint that is due, at most 16
reports, into the state of its own interface; tick key repeat; look at
every port of every host again after 64 ms with no report; then sleep on
its inbox until the next endpoint is due, at most 16 ms, answering a request
if one comes. An endpoint is asked as often as the controller serves it, and
once quiet for a second every 8 ms. Each port is tried at most three times
a minute, however often its device reconnects. Hubs are those of driver.usb_hub0,
which brings up their ports and gives each device below one as a virtual
port.

## Failure model

Malformed descriptors return `E_INVAL`. Valid descriptors without HID
interfaces return `E_NO_HID`. A report descriptor is walked under hard
bounds (512 items, 8 nested collections, 4 pushed globals, 8 report IDs,
report size times count and each report at most 2048 bits) and refused
whole when it passes one, is cut inside an item or longer than one read,
or leaves a collection open; its interface is then left unbound. An unknown
operation is answered `E_BAD_OP` without a body and `E_INVAL` with one.
Oversized or malformed reports are rejected and do not mutate event state.
On the interrupt path, a boot keyboard report that is not exactly eight bytes
changes nothing, and a rollover report (an error code in a key slot) keeps
the held keys held and makes no key event.

The host controller is looked up through `MkServiceLookup` up to 100 times,
20 ms apart and asleep in between; with no `driver.xhci0` after that the
capsule logs one line and exits `EXIT_ABSENT` (2). It used to retry with
yields and no bound, a spin for the life of a machine without xHCI.

## Current implemented surface

- USB configuration descriptor validation.
- Boot HID keyboard and mouse interface discovery.
- Interrupt IN endpoint extraction.
- Boot keyboard and boot mouse report normalization.
- Bounded report descriptor parser (HID 1.11, 6.2.2) into a small layout:
  keyboard modifiers and key slots, mouse buttons, X, Y and wheel, absolute
  X and Y for tablets, pens and touchscreens (the first contact), Mute,
  Volume and Power on consumer and system control collections, with report
  IDs.
- Keyboard, mouse and pointer state per bound interface, released whole
  when the device leaves. A button release the kernel input ring refuses is
  posted again: with the next report while the device is plugged in, and on
  each pass of the poll loop once it is gone, for at most 8 gone devices.
- Gamepads, read through their report descriptors.
- State counters for descriptor probes and report ingestion.
- Key, motion and button events posted to the kernel input ring.
