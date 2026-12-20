# capsule_acpi: processors, errors and platform controllers

This page covers the processor records, \_S5, battery trip points, display
adapters and backlights, hardware error tables, hotkeys, platform controllers
with no PCI function, and USB Type-C through UCSI.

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
`userland/capsule_acpi/data/platform_ids.tsv` and whose evaluated _CRS names a memory window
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
