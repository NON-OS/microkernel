# capsule_acpi: hot plug

This page covers hot plug and docking through firmware Notify, and native PCI
Express hot plug.

Hot-plug and docking: a bus check, device check or device check light
(Notify 0, 1, 4) on a device with an `_ADR`, a dock (`_DCK`) or an
ejectable device re-reads `_STA` for it (and, for 0 and 1, everything
below it, parents first; below a device found gone nothing is asked). A
device that is there is powered to D0 if firmware can, and each function
that answers goes to the kernel for one probe (`MkPciProbeFunction`); one
that is gone has every function it stood for, and everything behind a
bridge among them, taken out with `MkPciDepart` mode 0, and the kernel
revokes the interrupt routes of the holder, DMA grants and domain, port and
MMIO grants and claim before it answers. A listed platform controller
(no function, a `_HID` record) found gone leaves the same way by its
record id (modes 2 and 3); one found there with no record is published. A dock found present is docked
with `_DCK(1)` first, then locked in with `_LCK(1)` when it has one; a
device that brings new functions is locked in the same way. An eject
request (Notify 3) is taken for a device with `_EJ0`, or with an `_RMV`
that answers 1, and waits while any
function it takes with it (the device, all below it, and for a dock all
that names it in `_EJD`) is held, retrying every 2 s; then each function
leaves the table with mode 1 (refused while held), the device is
unlocked with `_LCK(0)`, a dock is undocked with `_DCK(0)`, and
`_EJ0(1)` runs. A step that fails after the unlock locks it again. A
removable device with no `_EJ0` is said free to take out, and has 60 s
before it is looked at again. If `_STA` still says present 5 s after
`_EJ0`, the device is looked at again and probed back; platform records
an eject took out are published again when firmware refuses it. One `hotplug` line
per arrival, departure, dock, undock, wait and eject. The Notify values
and the `_EJ0`, `_DCK`, `_LCK` and `_RMV` values are recalled,
unverified.

Native PCI Express hot plug (`userland/capsule_acpi/src/hotplug/native/`) sits behind one
switch, `boot::osc_host::NATIVE_HOT_PLUG_ON`, which is off: the host
bridges' _OSC then claims nothing and firmware keeps hot plug. Turned
on, _OSC asks for native hot plug and the capability structure, and
each port the kernel answers to `MkAcpiSlot` is polled every 50 ms. The
kernel chooses them from its own enumeration: root or downstream ports
with Slot Implemented and a hot-plug capable slot, below a bridge whose
_OSC granted native hot plug. It finds their PCI Express capability
itself, and the capsule reads only Slot Capabilities, Slot Control, Slot
Status and Link Status. Writes go only to the indicators and power
controller in Slot Control, and to the change bits of Slot Status; a value
with any other bit is refused. The kernel also names a port secondary
bus and the functions its table holds below it, so the capsule never
reads a bridge bus numbers or capability list. Its change bits are
cleared, and no hot-plug interrupt is enabled. A card is there when presence says so
and, where the port reports it, its link is up.
- It is probed (MkPciProbeFunction) once up for 100 ms.
- Its functions depart (MkPciDepart, gone) once it has been away for
  100 ms, so their holders get DGON and their windows are fenced.
- The attention button ejects after 5 s unless pressed again. Each
  function departs in eject mode, which is retried every 2 s while one is
  held; then slot power goes off where the slot has a controller.
- A card whose link is not up within 1 s is let go.
- An unpowered slot with a card is powered on, but never while its
  retention latch is open (where the slot has a latch sensor): an open
  latch makes the card absent, so it departs, and the slot is kept
  unpowered.
- A power fault the slot latches takes out what was probed, cuts power,
  and holds the slot off until its card is taken out or the button is
  pressed (not while the fault or an open latch is still seen).

Functions are probed only on the secondary bus of the port, and no BARs or
bus numbers are assigned. A card whose BARs firmware did not assign
joins the table marked unusable. The 100 ms after link up, the 5 s
button window, the 1 s command bound and every register offset are
recalled, unverified; the 100 ms debounce, 1 s link grace, 2 s retry and
50 ms poll are this capsule.
