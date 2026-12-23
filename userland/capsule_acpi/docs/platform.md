# capsule_acpi: platform devices

This page covers how the capsule serves a hardware-reduced platform, the
embedded controller, batteries and AC adapters, buttons and the lid, the
power-off press, thermal zones and passive cooling.

A hardware-reduced platform (the HW_REDUCED_ACPI flag of the FADT; every Arm
one) has no SCI, PM1 or GPE blocks. There the capsule finds its Generic
Event Devices (ACPI0013) and logs each with its _CRS interrupts (trigger,
polarity, sharing, wake) and whether it has _EVT. They are not served
until the kernel can grant a GED interrupt to the capsule.

The embedded controller is found first, from the ECDT or the PNP0C09
device _CRS, so its fields work during _REG and _INI; EmbeddedControl is
connected only once it is. Its accesses take the Global Lock when its _GLK
says so. Its GPE is served by the capsule: while SCI_EVT is set, QR_EC and
the matching _Qxx, at most 32 at a time.

Batteries (PNP0C0A) and AC adapters (ACPI0003) are read at start, every
minute, and on their Notify (0x80 state, 0x81 information): _STA
battery bit, _BIX or else _BIF, _BST, _PSR. The charge over all batteries,
whether any is charging or discharging, and whether AC is online go to
the kernel through `MkAcpiPower`, which MkBatteryStatus then answers from
while the report is under three minutes old.

Power buttons (PNP0C0C), sleep buttons (PNP0C0E) and lids (PNP0C0D) that
report through AML are served on their Notify. A sleep button press is
logged and posted to the shell as KEY_SLEEP (0x1309), which says on screen
that NONOS does not sleep: it has no sleep state, and the machine stays on.

A lid _LID is read at start, on 0x80, and again every 2 s, so a Notify
firmware never sends is caught within that. Any lid open reads as open.
- On a change the kernel posts the shell one key, KEY_LID_CLOSED (0x1305)
  or KEY_LID_OPENED (0x1306), through the input path the Power key takes,
  for the lock of the shell.
- The kernel records the change only once the input of the shell has taken
  it. If not, it answers EAGAIN and the next reading tells it again. The
  first reading is told too, so the shell learns the lid it starts with.
- Nothing acts on the lid itself: whether a close powers off is a project decision.

A power-button press runs the wiped power-off: one `power off with the
wipe` line, then AdminShutdown, which wipes on the way down, with no
confirmation. That covers a PNP0C0C Notify 0x80, and the fixed PM1 button
whenever the FADT does not name a control-method one.
- Once its SCI is bound, the capsule enables the fixed button and tells the
  kernel (`MkAcpiEvent` BUTTON_TAKEN, 7). The kernel poll of
  PWRBTN_STS then stands down while this capsule lives, so the bit has one
  reader. A capsule that dies gives the button back to the poll.
- A press within 500 ms of the one before is a bounce.
- A press before the first publish pass is 2 s old is ignored, with a line,
  so a status bit stuck from before boot never powers the machine off.
- Should the kernel refuse AdminShutdown, the press goes to the desktop as
  its Power key, as before.

Thermal zones are read at their _TZP interval (every 30 seconds when they
give none), and on Notify 0x80, 0x81 (trip points changed) and 0x82 (device
lists changed). Each _ACx level runs the fans its _ALx names, by _FSL when
the fan has one, else by D0 and D3 through its _PR0 power resources,
counted across fans that share them; a level stays on until the zone is two
degrees below it, and a fan over a zone that cannot be read runs. The
hottest temperature and the trip points reached go to the kernel through
`MkAcpiEvent`. _CRT is believed on two readings a second apart. A zone
reaching it runs the wiped power-off at once, before the thermal of firmware
shutdown can cut power without the wipe. Should that be refused, the kernel
asks the desktop to shut down, and powers off itself if the zone is still
critical 30 seconds later.

Passive cooling (_PSV) is reported, and the capsule keeps a limit per zone.
A zone qualifies when it has believable _TC1, _TC2 and _TSP and a _PSL
that names processors. Every _TSP it steps the limit by `nonos_aml` rule
(ACPI 11.1.5, recalled). The limit is a percentage of full performance. It
falls only at or above _PSV, and below _PSV it climbs back to 100. While
the zone is engaged, it is read every _TSP. Each processor takes the lowest
limit of the zones that name it, and the capsule hands that ceiling to the
kernel through the project-only `MkAcpiThermalLimit` whenever it changes.
The kernel keeps the ceiling beside the processor _PPC
(`cpu_store::thermal_limit`). Nothing acts on it until the kernel
frequency control reads it, and the capsule never drives a P-state
itself. A zone with no qualifying constants stays report-only, and the
critical trip still powers the machine off.
