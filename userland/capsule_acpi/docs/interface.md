# capsule_acpi: the interface contract

This page covers the service port, which services each op answers, and the ops
STATUS to THERMAL.

## Interface contract

Service `service:4530:acpi`, reply `reply:4531:endpoint.acpi.reply`, held
to `power` and `desktop_shell` (`src/services/registry/held_table.rs`). Requests go through
`MkIpcRecvFrom` and replies through `MkIpcReply`; the wire format is in
`userland/capsule_acpi/src/server/protocol.rs`: an op byte, then a status word and the body.

Each op answers only the services named for it (`userland/capsule_acpi/src/server/policy.rs`,
proved in `capsule_acpi_proofs`), checked by the service the process of the sender owns (sender and owner
compared by thread group, through MkThreadGroup), owners asked of the
registry at each request; anyone else gets EPERM. BRIGHTNESS, POWER and
THERMAL: `power` and `desktop_shell`. PREPARE_SLEEP: `power`.
SET_BRIGHTNESS, SMBIOS and PCI_FIRMWARE: `desktop_shell`. SERIAL: the I2C
capsules, `driver.gpio0` and `driver.spi_hid0` (its HID-over-SPI facts
to `driver.spi_hid0` alone). DEVICE_POWER: any sender the endpoint admits but Settings, moves only for
the holder of the device. LEGACY: `driver.ps2_kbd0`. RADIO_SWITCH: the Settings app, which no other op answers. STATUS, DEVICE and any
other op: no one.

- STATUS (1): devices, routes, SCIs served, GPE methods run, refused region
  accesses, armed GPEs, notifications dropped.
- DEVICE (2, index): _STA, _ADR, _UID, _HID and the path of the device.
- BRIGHTNESS (3), the brightness wire, which the graphics drivers' native
  backlight is to serve too: the number of panels (at most 4), then for each
  its identity (u32, the output _ADR, matching the adapter _DOD), its
  level now (0xFF unknown), and its levels: a count and the percentages.
  ENOENT with no backlit output.
- SET_BRIGHTNESS (4, percent[, panel u32]): one panel, or every panel when
  none is named, to its level nearest the percentage. EINVAL above 100;
  ENOENT for an unknown panel; EBUSY when a display engine holds a named
  panel GPU, or it cannot be told (firmware never drives a panel the
  engine does); EIO when a _BCM failed.
- PREPARE_SLEEP (5, state): a shutdown is coming. \_TTS(5) and \_PTS(5)
  run, \_S5 is evaluated again, and its SLP_TYP values go to the kernel
  through `MkAcpiSleep`. EINVAL for any state but 5; ENOENT when \_S5 is
  unusable; EPERM from anyone but `capsule_power`, which calls it before
  `AdminShutdown`.
  States 3 (S3) and 0 (suspend-to-idle) are coded but behind one switch,
  `userland/capsule_acpi/src/suspend/switch.rs` `SUSPEND`, off until the maintainers decide
  (Decision 6); while it is off they answer EINVAL as before. With it on,
  S3 runs \_TTS(3), arms only the wake devices `WAKE_DEVICES` names,
  runs \_PTS(3) and \_SI._SST(3), and is undone (\_WAK(3), disarm,
  \_TTS(0)) when the half of the kernel answers NotWired, which it does until
  that half exists; suspend-to-idle calls the Low Power S0 Idle _DSM
  entry and exit notifications.
  Whatever the switch, every boot logs one line of what the machine
  offers: `sleep: S3 yes|no, S0 idle offered yes|no (FADT flag, LPIT
  states, LPS0 _DSM and the known UUIDs its body holds), entered never`.
  It is read only. The UUIDs are found in the _DSM bytes, and the _DSM
  is never called.
- POWER (6), the power wire: batteries and present ones; state bits (1
  charging, 2 discharging, 4 critical); the charge (0xFF unknown); the
  summed rate and the minutes left, to empty or full (u32, 0xFFFFFFFF
  unknown); AC (0, 1, 0xFF unknown); the unit (1 mA, 0 mW). Then the
  Type-C ports: a count (0 without UCSI, at most 8) and four bytes each,
  flags (attached, sourcing, a charger, can source, can sink, status
  unknown, session stopped), power operation mode, partner type and
  battery charging status. Then, port by port, a charger offers as
  read with GET_PDOS (a count and each source PDO u32, only from a
  Power Delivery charger, at most seven) and the contract taken (the
  the position of the request, then mV, mA and mW u32, as `nonos_ucsi::contract`
  reads the request against the offers). Read-only: nothing here asks a
  charger for power. Layout in `userland/capsule_acpi/src/server/typec_wire.rs`.
- THERMAL (7): the number of zones (at most 64), then per zone its
  temperature and _CRT in tenths of a kelvin (0 unknown or absent) and
  state bits (1 passive, 2 hot, 4 critical, 8 a fan it lists running).
