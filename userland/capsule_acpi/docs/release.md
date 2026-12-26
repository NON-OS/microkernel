# capsule_acpi: the release build

This page covers what the power-only build every image ships keeps and leaves
out.

## Release build

Every image builds this capsule with `release-power-only` (`Capsule.mk`),
which runs the battery, AC, lid and button path, what only reads, and the
backlight, and leaves out each other part that acts on the machine or the
broker (`userland/capsule_acpi/src/release/rule.rs`, its `SHIPPED` list;
`capsule_acpi_proofs` holds each gate to its call, each op to its answer
and the shipped defaults: the backlight on, hot plug and runtime wake
off). One `[ACPI] build: power only` line says which build ran (`build:
full` without the feature, which runs all of this README). In 0.9.4 hot
plug and runtime wake ship off and the backlight ships on.

Cooling by the OS is not shipped in 0.9.4: the service reads no thermal
zone, turns on no fan and sets no passive limit. The firmware, its embedded
controller and the processor's own thermal control keep the machine cool,
as they do before any OS starts. The test image's row for this build
(`acpi-power-only`) checks that the service says so and claims no cooling;
the cooling cases are host tests in `capsule_acpi_proofs`.

What is left off is never silent where a person may look for it. At start
the power-only build says "Hot plug is off in this release: ..." and
"Runtime wake is off in this release: ...". When firmware then asks for a
device check or an eject on a device that can come and go, or a device
asks to be woken, the service says which device and that it is left as it
was; when a driver asks DEVICE_POWER, it says the request was refused
(once a minute for each driver; `release/off_words.rs`).

| piece | what it does | in the power-only build |
|---|---|---|
| tables, `MkAcpiLoaded` | the namespace, measured | runs: needed |
| EC found (ECDT, PNP0C09) | its fields usable in _REG and _INI | runs: needed |
| regions connected, `_REG` | EmbeddedControl among them; the EC fields of the firmware wait on it | runs: needed |
| `\_SB._INI`, every `_INI` | firmware sets itself up, the path of the EC among it | runs: needed |
| ACPI mode, runtime GPEs, SCI | the EC GPE and _Qxx, the Notify a battery, adapter or lid sends | runs: needed |
| `_STA`, `_BIX`/`_BIF`, `_BST`, `_PSR`, `MkAcpiPower` | the bar battery | runs: needed |
| lids (`_LID`, 2 s poll), PNP0C0C/PNP0C0E Notify | the lock of the shell, the Power key | runs: needed |
| low and critical battery to the kernel | the watch of the kernel: ask the desktop, then power off | runs: needed |
| inventory, `_PRT`, SMBIOS, serial, legacy, `MkAcpiProximity`, PCI `_DSM` 5/7/9, hotkey names, the sleep line | read and reported | runs: only reads |
| `\_PIC(1)` | firmware choice of _PRT; nothing in NONOS routes from it | left out |
| `_OSC`, platform, host bridges | firmware ownership of PCIe controls; with none published, firmware keeps them all | left out |
| `\_S5` to `MkAcpiSleep`, PREPARE_SLEEP (`\_TTS`, `\_PTS`) | changes the soft-off the kernel already does | left out: answers EPERM, and capsule_power goes on |
| reserved ranges (`MkAcpiReserved`) | the broker refuses grants over them | left out, until a laptop shows no driver loses a grant |
| hidden functions' `_PS0`, probe, D3cold a minute later | powers devices | left out |
| hot plug, `_DCK`, `_LCK`, `_EJ0`, native slots | adds and takes out functions | left out: said at start, and when firmware asks |
| platform records (`MkAcpiPlatformDevice`) | new claimable I2C, SD and GPIO hosts | left out |
| `_BTP` | writes the trip point of the battery | left out: polled every minute instead |
| the capsule wiped power-off | AdminShutdown on a press, _CRT or a critical battery | left out: a press goes to the desktop as its Power key; the watch of the kernel acts on a critical battery |
| the fixed button hand-over (`BUTTON_TAKEN`) | the poll of the kernel stands down | left out: the poll keeps the button |
| cooling | fans by _FSL or _PR0, `_SCP`, passive limits, the _CRT power-off | left out: firmware and the EC keep the fans |
| processors | their `_OSC`, records for frequency and idle control | left out |
| backlight | `_BCM`, the brightness keys | runs: SET_BRIGHTNESS answers the desktop shell |
| hardware errors | HEST blocks acknowledged to firmware | left out |
| port facts, external ports | broker flags | left out |
| Type-C (UCSI) | PPM_RESET, the session | left out |
| DEVICE_POWER (runtime wake, D-state moves) | moves a device's power, wakes it | left out: EPERM, said in plain words, and so is a device's wake |
| GPIO_EVENT, SET_POWER_CAP | methods run, a cap written | left out: EPERM |
