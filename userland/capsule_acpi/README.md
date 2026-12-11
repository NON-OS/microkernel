# capsule_acpi

`acpi` runs the firmware of the platform: the DSDT and SSDTs, in the AML of NONOS
interpreter (`userland/nonos_aml`), in a capsule where a broken or hostile
table can stop this capsule and nothing else. It brings the platform
devices up, reports what firmware describes, and serves the SCI.

## Role

```text
   kernel                                   capsule_acpi
   ------                                   ------------
   MkAcpiTable  -- checked copies -->  FADT, DSDT, SSDTs --> nonos_aml namespace
   MkAcpiRegion -- one grant per  -->  SystemMemory windows (mapped)
                   OperationRegion     SystemIO windows
   MkAcpiPort   -- in / out       -->  SystemIO fields, PM1 and GPE registers
   MkAcpiPci    -- config access  -->  PCI_Config fields
   MkAcpiSlot   -- four registers -->  native hot-plug slots
   MkAcpiPower, MkAcpiEvent  <---      batteries, buttons, lid, thermal
   MkAcpiSleep               <---      \_S5 (start, and PREPARE_SLEEP)
   MkAcpiCpu                 <---      _PSS _PCT _PPC _CST _CPC _LPI, per processor
   MkAcpiThermalLimit        <---      the ceiling of passive cooling, per processor
   SCI record (PNP0C08)
     MkDeviceClaim, MkIrqBind  --->    SCI: fixed events, _Lxx/_Exx, Notify
                                       port 4530: STATUS, DEVICE
```

At start it loads the tables, connects SystemMemory, SystemIO and
PCI_Config (running each scope _REG), calls `\_PIC(1)`, negotiates `_OSC`
(platform-wide with nothing claimed; each PCI host bridge supporting
extended configuration space and MSI, querying for every PCIe control
(native hot plug, SHPC, PME, AER, the capability structure, LTR, DPC) and
committing only `boot/osc_host.rs::CLAIM`, which is nothing; what was
offered and what was granted go to the kernel through `MkAcpiOscGrant`
with the buses of the bridge, for its AER and hot plug to read), runs
`\_SB._INI` and every present device `_INI`, reads the inventory and every
`_PRT`, enters ACPI mode, arms the runtime GPEs and binds the SCI.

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
logged, as NONOS has no sleep state yet.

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

Every processor, a Processor object (by its ProcID) or an ACPI0007 device
(by its _UID), has its _PSS, _PCT, _PPC, _CST and _CPC read at start and
handed to the kernel through `MkAcpiCpu`, one record per processor, for
the kernel frequency and idle control; a part whose register lies
outside memory, I/O, PCC or fixed hardware is left out. The record also
carries the processor _LPI and that of each processor container
(ACPI0010) it sits in, nearest first, each container named by its _UID;
the walk stops at a container with no _UID or no usable _LPI, since the
level below names its states by position. They are read again on the
processor Notify 0x80, 0x81, 0x82, 0x83 and 0x85, and on a container 0x81
for every processor under it. One `[ACPI]
cpu` line is logged for each run of processors with the same tables. Each
processor `_OSC` (the processor UUID of Intel) is evaluated first, since firmware
often loads those tables from it. It is committed once, with no query first,
and declares only the bits `cpu/caps.rs` ties to a kernel feature that is
present; every feature reads false today, so the word is 0, and a bit turns on
only with the kernel code that honours it. The answer of Firmware is logged on one
`cpu _OSC` line. `_PDC` is not evaluated. Nothing is entered from
here.
Throttling (_TSS, _PTC, _TPC and _TSD) is read too, read-only, and shown
on the `[ACPI] cpu` line when firmware lists states; it is not in the
record, and nothing throttles a processor.

\_S5 is evaluated at start too, with nothing run, and its SLP_TYP values
handed to the kernel through `MkAcpiSleep`, so soft-off works on a laptop
whose \_S5 is a method even when the shutdown does not come through
`capsule_power`.

A battery _BTP is set to its warning capacity, so crossing into low
notifies. A discharging battery at or under its warning capacity is told
to the kernel once as low; one at its low capacity, or with _BST
critical bit, is told as critical at every reading (every 10 s while it
lasts). Becoming critical runs the wiped power-off at once. Should that be
refused, the kernel asks the desktop to shut down, then powers off 30 s
later if it still is. Each zone gets _SCP(0), active cooling first.

Display adapters above backlit outputs get _DOS(0): firmware keeps output
switching and the AC/battery brightness change. Their _DOD IDs are logged.

Hardware errors (ACPI 6.5, chapter 18): BERT is read once at start and the
fatal error the last boot ended in, if any, logged. HEST enabled GHES and
GHESv2 sources are kept: polled ones are read at their interval (never
faster than 100 ms), SCI ones when an Error Device (PNP0C33) is notified.
Each record is logged on one `[ACPI] hw error` line by section type
(processor, platform memory, PCI Express) and counted by severity on the
the posture line of kernel through `MkAcpiHwError`; the block is then given back
to firmware (status cleared, the Read Ack of GHESv2 written). Other source types
(machine check, AER, NMI) are listed, not served.

Hotkey sources are logged by the name firmware gives each event, never a
guessed meaning: WMI mappers (PNP0C14) with their _WDG event GUIDs, and on
Notify the GUID and the data _WED returns; the HID event of Intel filter
(INT33D5) with the code of HDEM; the virtual buttons of Intel (INT33D6) with the
Notify value. The Intel codes are marked unverified until a laptop shows
them.

Backlit outputs are the devices defining both _BCL and _BCM (appendix B).
Their levels come from _BCL and their level now from _BQC; brightness is
not changed at start. The backlight of a panel has one owner, the display
engine driving it (F-96):
- **Keys.** The brightness keys arrive as Notify on the output, or on the
  graphics adapter above it. 0x86 and 0x87 go to the shell as
  KEY_BRIGHTNESS_UP (0x1307) and KEY_BRIGHTNESS_DOWN (0x1308), on the
  the path of lid through the kernel. The shell asks the engine. 0x85, 0x88
  and 0x89 are logged and left. These codes are recalled, unverified.
- **_BCM.** It runs only for a panel whose GPU (the adapter of the output, as a
  PCI function) the broker says nobody claims: the boot framebuffer
  panel with no engine yet. `_DOS` is not called, so firmware keeps
whatever switching and brightness policy it booted with.

Platform controllers with no PCI function (I2C, SD/eMMC and GPIO hosts
such as AMD and the LPSS parts of Intel) are published to the broker: each
present and enabled device whose _HID, or else a _CID, is on
`data/platform_ids.tsv` and whose evaluated _CRS names a memory window
goes to the kernel through `MkAcpiPlatformDevice` with its windows, its
first interrupt and its path (encoded by the codec of the kernel, mounted
from `src/hardware/broker/acpi/`), and becomes a claimable device the kernel
holds to its region rule. The list names where each id is documented;
every id in it is marked unverified. One `[ACPI] platform` line per
listed device: its broker id, the refusal of the kernel, or why it was passed
over. No IOMMU domain confines them yet (no ANDD or IVRS ACPI-HID parse).

USB Type-C connectors are read through UCSI when firmware declares the
PPM (USBC000, or PNP0CA0 by _CID): the mailbox at its _CRS memory window,
the _DSM write and read functions to signal it, and `nonos_ucsi` for
the protocol (PPM_RESET, notifications on, GET_CAPABILITY, each
connector capability and status). A Notify on the device reads the
CCI; the connectors it names are read a few per pass and their changes
acknowledged. Read-only: no role swap, no alternate mode. A PPM that
stops answering costs at most 100 polls of 1 ms per command; it is reset
and walked again after 0, 5 and 10 seconds, then left alone. More than
32 notifications in a second are set aside for 2 seconds and every port
read after. One `[ACPI] ucsi` line per port that changes, and one per
change in the state of the session. The UCSI constants are recalled, not
read from the published specification (unreachable when written).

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

Native PCI Express hot plug (`src/hotplug/native/`) sits behind one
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

## Release build

Every image builds this capsule with `release-power-only` (`Capsule.mk`),
which runs the battery, AC, lid and button path and what only reads, and
leaves out each part that acts on the machine or the broker beyond it
(`src/release/rule.rs`; `capsule_acpi_proofs` holds each gate to its call
and each op to its answer). One `[ACPI] build: power only` line says
which build ran (`build: full` without the feature, which runs all of
this README).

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
| hot plug, `_DCK`, `_LCK`, `_EJ0`, native slots | adds and takes out functions | left out |
| platform records (`MkAcpiPlatformDevice`) | new claimable I2C, SD and GPIO hosts | left out |
| `_BTP` | writes the trip point of the battery | left out: polled every minute instead |
| the capsule wiped power-off | AdminShutdown on a press, _CRT or a critical battery | left out: a press goes to the desktop as its Power key; the watch of the kernel acts on a critical battery |
| the fixed button hand-over (`BUTTON_TAKEN`) | the poll of the kernel stands down | left out: the poll keeps the button |
| cooling | fans by _FSL or _PR0, `_SCP`, passive limits, the _CRT power-off | left out: firmware and the EC keep the fans |
| processors | their `_OSC`, records for frequency and idle control | left out |
| backlight | `_BCM`, the brightness keys | left out: SET_BRIGHTNESS answers EPERM |
| hardware errors | HEST blocks acknowledged to firmware | left out |
| port facts, external ports | broker flags | left out |
| Type-C (UCSI) | PPM_RESET, the session | left out |
| DEVICE_POWER, GPIO_EVENT, SET_POWER_CAP | moves, methods run, a cap written | left out: EPERM |

## Microkernel contract

Every table it is handed is measured by the kernel. At the first hand-out,
before any `_INI` can run, the kernel reads every table it knows, in a
fixed order:
1. the FADT, then the DSDT, then each SSDT as the root table lists them,
   which is the load order of the capsule;
2. then the rest by signature value, so MADT, DMAR or IVRS and the other
   tables the kernel parses itself are covered too.

The FACS is left out, since firmware writes it. Each table becomes a
44-byte record: signature, instance, length and BLAKE3 digest. A later
hand-out adds a record only if the bytes changed.

A table AML loads at run time is measured too, whether by `Load` from an
OperationRegion or a buffer, or by `LoadTable`:
1. The interpreter offers the exact bytes it is about to load to its host.
2. The capsule hands them to the kernel (`MkAcpiLoaded`).
3. The kernel checks them as one whole table and adds a record whose
   instance has bit 31 set.

If the kernel refuses (a malformed table, or a list already full, which
marks the registry incomplete), the table is not loaded and AML sees a
failed load. Only the bytes handed over are ever loaded. One digest over the
list is the pid 0 entry of the attest registry, so the root an attestation
signs moves when the AML of the machine does; `MkAcpiMeasured` returns the
list for the About screen and a verifier. Nothing is refused on it.

Every register it touches comes through the ACPI of the kernel grant rule
(`src/hardware/broker/acpi/rule/`): SystemMemory only over the memory of firmware or unclaimed device space, never the allocator RAM or the
interrupt, timer and IOMMU hardware; SystemIO outside the legacy devices the
kernel runs; PCI_Config writes never to the function of another capsule, never
to a bridge bus numbers, windows or secondary status (0x18 to 0x2F), and
never changing the bus mastering of a bridge. Such a refusal is logged once per
function and offset. Each
grant is one `[ACPI] region` line on serial and a count on the
`[ACPI] posture` line. It claims one device, the SCI record, and no PCI
function, and does no DMA. It adds functions to the device table and
takes them out (`MkPciProbeFunction`, `MkPciDepart`); both answer only
the owner of the `acpi` service.

Start runs in two parts. The first publish pass (`src/boot/first.rs`):
the namespace loaded and `_INI` run, the host bridges' `_OSC`, the reserved
ranges and proximity domains, each hidden function `_PS0` and probe (with
the readiness waits) within 2 s, and the platform records in `_DEP` order.
Then `MkAcpiFirstPass` tells the kernel, once; init spawn of the families
this capsule publishes waits on it, and a restarted capsule never blocks
init again, since the flag is never cleared. Only after it: the events (the
EC among them), batteries and AC, buttons, cooling, processors,
backlight, hotkeys, hardware errors, any hidden function left over, the
native hot-plug ports, port facts and the Type-C session.

## Authority

`CAPSULE_REQUIRED_CAPS := 0xA0000058018`: IPC (0x8) to serve port 4530;
Memory (0x10) for the heap and the objects of the interpreter; DeviceEnum (0x8000)
to find the SCI record and for MkAcpiDeviceName; Driver (0x10000) to claim it;
Irq (0x40000) to bind it; AcpiOwner (0x20000000000) for the ACPI calls,
MkSmbiosTable and the late PCI probe; PowerControl (0x80000000000) for
AdminShutdown. Debug (0x100) is optional, for its serial lines. No Admin, so
no grant, revoke, kill of another process or window launch. No Mmio, Dma or
Pio.

## Interface contract

Service `service:4530:acpi`, reply `reply:4531:endpoint.acpi.reply`, held
to `power` and `desktop_shell` (`src/services/registry/held_table.rs`). Requests go through
`MkIpcRecvFrom` and replies through `MkIpcReply`; the wire format is in
`src/server/protocol.rs`: an op byte, then a status word and the body.

Each op answers only the services named for it (`src/server/policy.rs`,
proved in `capsule_acpi_proofs`), checked by the service the process of the sender owns (sender and owner
compared by thread group, through MkThreadGroup), owners asked of the
registry at each request; anyone else gets EPERM. BRIGHTNESS, POWER and
THERMAL: `power` and `desktop_shell`. PREPARE_SLEEP: `power`.
SET_BRIGHTNESS, SMBIOS and PCI_FIRMWARE: `desktop_shell`. SERIAL: the I2C
capsules, `driver.gpio0` and `driver.spi_hid0` (its HID-over-SPI facts
to `driver.spi_hid0` alone). DEVICE_POWER: any sender the endpoint admits, moves only for
the holder of the device. LEGACY: `driver.ps2_kbd0`. STATUS, DEVICE and any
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
  `src/suspend/switch.rs` `SUSPEND`, off until the maintainers decide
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
  charger for power. Layout in `src/server/typec_wire.rs`.
- THERMAL (7): the number of zones (at most 64), then per zone its
  temperature and _CRT in tenths of a kelvin (0 unknown or absent) and
  state bits (1 passive, 2 hot, 4 critical, 8 a fan it lists running).
- SERIAL (9, index): one device on an I2C, SPI or UART bus, from the
  evaluated tables (_STA, then _CRS, _DSM and _DSD, after _INI): bus kind,
  address or chip select, speed, the HID-over-I2C descriptor register from
  _DSM function 1, the GpioInt pin or GSI with its trigger, polarity and
  wake, the bus and GPIO controllers' _UID and paths, the bus
  the key of the controller (1 << 63 | its broker device id, for a PCI function
  and a platform controller alike; the `_ADR` slot is all ones, since no
  capsule is given a function numbers), the SPI connection data
  bits, clock phase and polarity and wire mode (SpiSerialBusV2; one with
  a reserved value is refused), for a PNP0C51 device HID over SPI _DSM
  facts (report addresses, opcodes, flags; only the documented functions
  its function 0 offers), and the count of such devices. Layout in
  `src/serial/wire.rs` and `src/serial/wire_spi.rs`. Answered to
  `driver.i2c_pci0`, `driver.i2c_hid0`, `driver.gpio0` and
  `driver.spi_hid0`. Each device is
  logged at start on one `[ACPI] serial` line. The HID-over-SPI bytes are
  zero for any reader but `driver.spi_hid0`.
- DEVICE_POWER (10, verb, state, device id): a device D-state (ACPI
  6.5, chapter 7), a PCI function or an ACPI-bus device. Any caller the
  port admits may read it; only the pid holding the claim of the device (asked
  of the kernel through `MkAcpiFunctionOf`, or `MkAcpiDeviceName` for an
  ACPI-bus device, found by its path or its `_HID` and `_UID`) may move it. A move turns the new state power
  resources on in ResourceOrder, runs _PSx, then gives the old state
  back; a fault undoes the move. D1 and D2 need _PSx or _PRx; a device in
  a low-power state goes back to D0 first. The fans and the devices
  share one power-resource count. A driver sets D0 after its claim, which
  powers up a device firmware left off. A PCI function moved to D0 from
  D3hot or D3cold is answered only once it may be touched: 10 ms from
  D3hot, 100 ms from D3cold (a reset), or less when its host bridge
  function 9 says so; never more (`src/dpower/ready.rs`). The same
  selector covers D1 (none) and D2 (200 us). A PCI function is moved only
  for the holder of its claim. D3cold is refused (ELOSES, -95) until the bridge
  and the link above it are handled too. D3hot without No_Soft_Reset is
  allowed only while the kernel offers `MkAcpiRestoreFunction` (asked once
  at the first move), which puts a claimed function BARs back
  after any move into D0 from D3, before the holder is answered; ELOSES if
  a BAR would not stick and the kernel released the claim. Without the call such a D3hot is refused too. Decoding and bus
  mastering are the driver to turn back on after the reset
  (`src/dpower/keep.rs`). Layout in `src/dpower/wire.rs`.
  Its holder may also arm the device to wake while the system runs
  (verbs 2 and 3, runtime wake): `_PRW` power resources taken through
  the shared pool, `_DSW(1, 0, D)` or `_PSW(1)`, then the wake GPE
  enabled, served by firmware `_Lxx` or `_Exx`. A target deeper than
  `_S0W` (D3hot when there is no `_S0W`) is refused, and so is an event
  firmware gave no method. Nothing is armed by default. Each
  Notify(device, 2) is counted, and only the holder that armed it is
  told the count, after the path in its replies. A device whose claim
  is released, or whose holder exits, has its wake disarmed within 2 s,
  newest armed first; one that departs has it dropped at once, with no
  method run on the device that left.
  Verb 4, a get like verb 0, adds the sleep facts of the device, read and
  never armed: `_S0W`, `_S3D`, `_S4D`, `_S3W`, `_S4W` and `_PRW`
  deepest sleeping state, one byte each, 0xFF where it has none.
  At boot, a device the tables describe under a PCI root (present and
  enabled by _STA, with _PS0 or _PR0, its _ADR reached only through real
  PCI-to-PCI bridges) whose function reads all ones gets its D0 and one
  `MkPciProbeFunction`: the kernel reads that function and adds it to the
  device table if it answers. One that does not is put back to D3cold at
  once; one no driver has claimed a minute after start is too.
- LEGACY (11, index): the legacy devices the namespace declares
  (PNP0303 keyboard, PNP0F13/PNP0F03 mouse, PNP0501/PNP0500 UART, PNP0B00
  RTC, PNP0103 HPET, PNP0100 PIT; by _HID or _CID, present by _STA) with
  their evaluated I/O, memory and interrupt resources. Every reply starts
  with the count, the 8042 verdict and the IAPC_BOOT_ARCH flags of the FADT:
  an 8042 is there when the namespace declares a PS/2 port or the FADT
  says so, and otherwise the PS/2 driver leaves 0x60 and 0x64 alone.
  Layout in `src/legacy/wire.rs`. Logged at start, one `[ACPI] legacy`
  line each and one `[ACPI] 8042:` line.
- PROPERTIES (12, device id u64, offset u32): the device _DSD
  properties (device-properties UUID; integers, strings, references as
  namespace paths, packages nested four deep) and the data-only subnodes
  the hierarchical data extension hangs below it (four levels, 32 nodes,
  a loop read once), read by `nonos_aml::props`. Only the pid holding the
  the claim of the device may ask, through the same kernel claim test as
  DEVICE_POWER. The reply is the whole length u32 and up to 504 bytes
  from `offset`; a driver asks again from where the last page ended.
  Layout in `src/props/wire.rs`; a driver mounts `wire*.rs` to read it.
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
  event is refused (EAGAIN). Layout in `src/aei/wire.rs`.
- TIME_ALARM (14): the Time and Alarm device (ACPI000E), read-only, for
  the power service and the shell: a presence byte, _GCP, _GRT 16-byte
  time, and for the AC and DC timers _TIV, _TIP and _GWS. ENOENT without
  the device. Layout in `src/time_alarm/read.rs`.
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
  it, its reason cited. Layout in `src/quirks.rs`.
- HOLDER (21, pid u32, key u64): whether that pid holds the bus
  controller the key names, for `driver.gpio0` alone. The key is SERIAL
  form, 1 << 63 | broker device id; the claim test of the kernel is asked for
  an ACPI-bus device and for a PCI function alike. A key without the bit
  is refused (EINVAL). The body is 1 or 0. Layout in `src/server/holder.rs`.
- PCI_FIRMWARE (22, device id u64): what the PCI `_DSM` says of one PCI
  function, for the inventory, to `desktop_shell`: its host bridge
  boot-configuration rule (function 5) and device readiness durations
  (function 9), and its own firmware label (function 7). Only those three
  documented functions are evaluated, and only when function 0 offers
  them; no other is ever run. Function 9 also shortens DEVICE_POWER
  wait and boot probe of a function _PS0 woke. Read once at start, one `[ACPI] pci host`
  and one `[ACPI] pci label` line each. The UUID, revisions (3, then 2),
  function numbers and shapes are recalled, unverified. Layout in
  `src/pci_firmware/wire.rs`.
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

- Platform devices go to the kernel in _DEP order (ACPI 6.5, 6.5.8): each
  after the listed devices it depends on, a dependency that is not one of
  them counting when present by _STA (or when it is no device at all). A
  device with a dependency missing or naming nothing, or in a cycle, is
  still published, once, with the record `DEPS_UNMET` flag, which the
  table carries as `DEVICE_FLAG_DEPS_UNMET`; cycles come last. One
  `[ACPI] platform … published flagged` line each.
- Port facts, published once at start, not served on the port. Each USB
  the ports of the host (ACPI 6.5, 9.14: a container with _UPC or _PLD, three
  levels below the host) go to the kernel through `MkAcpiUsbPorts`, eight
  bytes a port: hub port above (0 for the root hub), port number, the
  _UPC facts (connectable, connector type), the _PLD facts (user-visible,
  lid, dock, panel) and a verdict, internal (not connectable, proprietary,
  hidden or in the lid), external (connectable and visible) or unknown. A
  host driver or hub walker reads them back by device id with
  `MkUsbPortFacts`. A PCIe port whose _DSD says ExternalFacingPort (and,
  beside it, DmaProperty) goes through `MkAcpiExternalPort`; the kernel
  reads the buses behind it from the bridge registers of the port and sets
  `DEVICE_FLAG_EXTERNAL` on the port and every function there, later ones
  included. Layout in `src/hardware/broker/acpi/usb_port_wire.rs`, mounted
  here by path. One `[ACPI] usb ports` or `[ACPI] external port` line each.

- Firmware-reserved ranges, published once at start before any device is
  woken. Every present PNP0C01 and PNP0C02 device evaluated _CRS (I/O
  Port, Fixed I/O, 24-bit, 32-bit and 32-bit fixed memory, and the Word,
  DWord, QWord and Extended address space descriptors of the memory and
  I/O types; a relocatable range keeps its whole span) goes to the kernel
  in one list through `MkAcpiReserved`, 24 bytes a range. The broker keeps
  them, only ever adding, and refuses from then on any MMIO, PIO or DMA
  grant that shares a byte with one; the BAR of a device wholly inside a
  reservation passes. It checks MCFG ECAM windows against them and adds
  `ECAM not reserved` to the posture line when one is not covered. Layout
  in `src/hardware/broker/reserved/wire.rs`, mounted here by path. One
  `[ACPI] reserved:` line.

- Proximity domains, published once at start. Each present PCI root
  bridge (PNP0A03, PNP0A08) with a _PXM of its own or an ancestor and a
  bus-number range in its _CRS goes to the kernel through
  `MkAcpiProximity` (segment, first and last bus, domain); the broker
  answers `MkDeviceNode` for a function on those buses unless an SRAT
  Generic Initiator names it. One `[ACPI] numa` line each.

## Privacy and persistence

It keeps nothing across boots. The tables it reads are the ones AML needs;
the kernel does not hand it MSDM, SLIC or the TPM tables.

## Failure model

A table the interpreter refuses adds nothing and the rest load. A method
that faults (budget, type, a refused region) stops that evaluation only. A
level GPE whose method fails is left disabled. No FADT or DSDT: it exits 2.

## Verification

`userland/nonos_aml_proofs` proves the interpreter, the event layer and the
platform layer this capsule runs; `userland/kernel_proofs` proves the grant
rule and the table checks.
