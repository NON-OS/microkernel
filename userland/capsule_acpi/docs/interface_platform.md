# capsule_acpi: the platform ops

This page continues [the interface contract](interface.md) with the ops LEGACY
to PCI_FIRMWARE and SMBIOS, and says why the shell power-off is not one of
them.

- LEGACY (11, index): the legacy devices the namespace declares
  (PNP0303 keyboard, PNP0F13/PNP0F03 mouse, PNP0501/PNP0500 UART, PNP0B00
  RTC, PNP0103 HPET, PNP0100 PIT; by _HID or _CID, present by _STA) with
  their evaluated I/O, memory and interrupt resources. Every reply starts
  with the count, the 8042 verdict and the IAPC_BOOT_ARCH flags of the FADT:
  an 8042 is there when the namespace declares a PS/2 port or the FADT
  says so, and otherwise the PS/2 driver leaves 0x60 and 0x64 alone.
  Layout in `userland/capsule_acpi/src/legacy/wire.rs`. Logged at start, one `[ACPI] legacy`
  line each and one `[ACPI] 8042:` line.
- PROPERTIES (12, device id u64, offset u32): the device _DSD
  properties (device-properties UUID; integers, strings, references as
  namespace paths, packages nested four deep) and the data-only subnodes
  the hierarchical data extension hangs below it (four levels, 32 nodes,
  a loop read once), read by `nonos_aml::props`. Only the pid holding the
  the claim of the device may ask, through the same kernel claim test as
  DEVICE_POWER. The reply is the whole length u32 and up to 504 bytes
  from `offset`; a driver asks again from where the last page ended.
  Layout in `userland/capsule_acpi/src/props/wire.rs`; a driver mounts `wire*.rs` to read it.
  EIO for a tree past 16 KiB.
- GPIO_EVENT (13, verb, controller device id u64, pin u16): the ACPI
  events the pins signal of a GPIO controller (ACPI 6.5, 5.6.5), for the
  driver holding the controller, through the same kernel claim test as
  DEVICE_POWER. LIST (0) answers the pins its _AEI lists as GpioInt
  (count u16, then pin u16, flags u8: edge, polarity, shared, wake, and
  debounce u16); _AEI is read once per controller. SIGNAL (1, pin) runs
  the pin _Exx or _Lxx (pins up to 255, two upper-case hex digits),
  else _EVT with the pin, and answers which ran. A pin _AEI does not list
  runs nothing (ENOENT); past 64 events a second on one controller an
  event is refused (EAGAIN). Layout in `userland/capsule_acpi/src/aei/wire.rs`.
- TIME_ALARM (14): the Time and Alarm device (ACPI000E), read-only, for
  the power service and the shell: a presence byte, _GCP, _GRT 16-byte
  time, and for the AC and DC timers _TIV, _TIP and _GWS. ENOENT without
  the device. Layout in `userland/capsule_acpi/src/time_alarm/read.rs`.
- TIME_SET (15, verb): for the power service alone, and only while
  `src/time_alarm/switch.rs::WRITES` is on, which it is not: ALARM (0,
  timer, seconds) arms a wake timer through _STV, TIME (1, 16 bytes) sets
  the clock of the firmware through _SRT. EPERM while the switch is off.
- QUIRKS (16, device id u64): the machine quirks of `nonos_smbios::quirk`
  that apply to the device the asking driver holds (the kernel claim
  test, as for DEVICE_POWER), on this machine: every SMBIOS field a quirk
  lists must match its value exactly or by prefix, and a field firmware
  left blank matches nothing. The device is known by its PCI vendor and
  device ids or its `_HID`. The body: a count, then the name of each quirk and
  value. The table ships empty; an entry comes with the unit that needs
  it, its reason cited. Layout in `userland/capsule_acpi/src/quirks.rs`.
- HOLDER (21, pid u32, key u64): whether that pid holds the bus
  controller the key names, for `driver.gpio0` alone. The key is SERIAL
  form, 1 << 63 | broker device id; the claim test of the kernel is asked for
  an ACPI-bus device and for a PCI function alike. A key without the bit
  is refused (EINVAL). The body is 1 or 0. Layout in `userland/capsule_acpi/src/server/holder.rs`.
- PCI_FIRMWARE (22, device id u64): what the PCI `_DSM` says of one PCI
  function, for the inventory, to `desktop_shell`: its host bridge
  boot-configuration rule (function 5) and device readiness durations
  (function 9), and its own firmware label (function 7). Only those three
  documented functions are evaluated, and only when function 0 offers
  them; no other is ever run. Function 9 also shortens DEVICE_POWER
  wait and boot probe of a function _PS0 woke. Read once at start, one `[ACPI] pci host`
  and one `[ACPI] pci label` line each. The UUID, revisions (3, then 2),
  function numbers and shapes are recalled, unverified. Layout in
  `userland/capsule_acpi/src/pci_firmware/wire.rs`.
- RADIO_SWITCH (25): the radio switch of the laptop as the firmware reports it,
  for the Settings app (`app.settings` and its other windows), so it can say
  the switch is off for a wireless card whose driver cannot read it. The
  first present device that is a Dell radio button (DELRBTN, DELLABCE) or a
  ThinkPad hotkey device (LEN0068, LEN0268, IBM0068), by _HID or _CID,
  answers: 24 bytes, the kind (1 Dell, 2 ThinkPad), seven zero bytes, then
  two u64s as the firmware gave them, Dell CRBT and GRBT, ThinkPad WLSW and
  0. The asker decodes them. Settings gets EPERM for every other op. ENOENT with neither device, EIO when its method does not
  answer. Read only. Layout in `userland/capsule_acpi/src/server/radio_wire.rs`.
- Not the shell power-off. `power.off` has one owner, capsule_power
  (P-08): the request of the shell goes there, and capsule_power asks
  this capsule to prepare soft-off (OP_PREPARE_SLEEP, \_TTS(5) and
  \_PTS(5)) before its own AdminShutdown. A POFF frame sent to `acpi` is
  refused like any unknown op.
- SMBIOS (8): the identity of the machine from SMBIOS (DMTF DSP0134), read
  once at start through `MkSmbiosTable` and walked by `nonos_smbios`: vendor,
  product, version, board vendor, board, BIOS vendor, version and date, and
  chassis, each a length byte and its text. Never a serial number or the
  UUID. ENOENT without SMBIOS. Logged at start on one `[SMBIOS]` line.
