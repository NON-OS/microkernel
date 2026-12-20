# capsule_driver_usb_hid: real hardware

This page covers what only a boot on real hardware can confirm and the notes
from real devices.

## Real hardware bring-up checklist

What only a boot on real silicon can confirm. The host proofs cover the parsers, the bring-up sequence against a model, and the bounded retry; these do not.

- On a machine without xHCI the capsule looks `driver.xhci0` up for about two seconds, asleep between tries, then exits `EXIT_ABSENT` (2); its `no controller present, not started` line needs the Debug capability, which this manifest does not grant, so confirm by the exit and by no CPU time accruing.
- Boot keyboards, mice and tablets report through xHCI; key repeat and modifiers behave; the layout cycles on Ctrl+Alt+Space.
- Hot-plugging a device after boot binds it on the next rescan.
- A keyboard or mouse whose interrupt endpoint has packets larger than 8 bytes (16, 32 or 64 are common) delivers keys and motion; each read asks `driver.xhci0` for at most 8 bytes, the most it accepts.
- Holding more keys than the keyboard can report, then letting go, leaves no key stuck and types no key twice.
- A keyboard volume and mute keys work; a gamepad or UPS moves and clicks nothing.
- Pulling out a keyboard with a key held stops its repeat and releases the key.

## Real hardware notes

- The configuration descriptor is read whole (its header, then
  wTotalLength bytes, up to 512), and SET_CONFIGURATION uses its own
  bConfigurationValue.
- Boot keyboards and mice get SET_PROTOCOL(boot); keyboards also get
  SET_IDLE(0), whose STALL is fine. One that STALLs SET_PROTOCOL stays in
  report protocol and is read through its report descriptor, so a report ID
  is never taken for modifier keys; it binds only if that is understood.
- The interfaces of a device in report protocol (media keys, system control, a
  report-protocol mouse or touchscreen) bind only through their report
  descriptors. One whose descriptor names none of those but lays out a
  Joystick or Game Pad binds as a gamepad; a security key (usage page F1D0h)
  or a vendor channel binds nothing, and its slot is given back.
- Each interface bound is claimed with the host (OP_CLAIM_INTERFACE), so a
  the other interfaces of composite device may be driven by another class
  driver on the same slot (the FIDO interface of a key by driver.fido0).
- The report descriptor of a gamepad gives its fields (Button page 1 to 32,
  Generic Desktop X to Wheel, the hat), with report IDs, Push and Pop,
  usage ranges and padding; hostile counts and nesting end bounded. Each
  change posts INPUT_KIND_PAD_BUTTON_DOWN/UP (code the button) or
  INPUT_KIND_PAD_AXIS (code the usage, x scaled to -32767..32767, the hat
  0 to 7 or -1), y the number of the pad; an unplugged pad lets its buttons up.
  The read of a pad is its whole packet, up to 64 bytes; others read at most 8.
- Every interrupt-IN endpoint of a composite device is polled on its own
  DCI, so a wireless keyboard and mouse receiver gives both.
- Devices behind hubs, docks and monitors bind through the virtual ports
  driver.usb_hub0 gives them;
  what each port came to is logged, which reaches the console only with the
  Debug capability.
