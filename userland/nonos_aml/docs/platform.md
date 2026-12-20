# nonos_aml: the platform interface

This page covers the answers to `_OSI`, `_OS` and `_REV`, events, and the
embedded controller.

## _OSI, _OS and _REV

Firmware written for Windows asks `_OSI` for the version strings Microsoft
publishes ("How to Identify the Windows Version in ACPI by Using _OSI",
learn.microsoft.com) and turns devices and features on by the answers.
Every string NONOS has a view on is one row of `exec::osi_table`. Each row
records whether the string is answered and how far NONOS honours what a yes
lets firmware do (`Honour`). It names the firmware paths a yes opens that
NONOS lacks (`unlocks`) and gives the reason. The firmware behaviour in the
reasons is recalled, and every row is marked unverified.

- **Windows strings.** The default `Personality` answers each of them,
  "Windows 2000" to "Windows 2022", as Windows does for its own string and
  every earlier one. `Personality::windows_up_to` caps the answers at a
  release, for a machine that needs it.
- **Feature group strings** of section 5.7.2 are not answered, even the
  two NONOS could honour, until the maintainers rule.
- **Vendor strings** such as "Linux" are not answered: they select paths
  tested against another system.

`_OS` is "Microsoft Windows NT"; `_REV` is 2.

## Events

`events::parse_fadt` reads the FADT the kernel handed over for the SCI,
SMI_CMD and ACPI_ENABLE, and the PM1 and GPE blocks, preferring an X_ field
that gives an address. Only System I/O blocks are reached; a block in memory
is refused. `enter_acpi_mode` writes ACPI_ENABLE to SMI_CMD and waits,
bounded, for SCI_EN. `handlers` finds \_GPE _Lxx and _Exx methods and
`wake_gpes` the events devices' _PRW name.

`Events::new` arms every event that has a method, sits in a block and is no
the wake event of the device; wake events are never enabled. `start` turns every GPE
off and clears it before arming, and enables in PM1 only the Global Lock
release, plus the power and sleep buttons if the `Policy` says so (off by
default: the kernel reads the power button itself). `on_sci` clears the
fixed events it serves, then for each pending armed GPE: disable, clear an
the status of edge event, run its method through the evaluator of the caller, clear a
the status of level event, re-enable. A level event whose method fails stays
disabled, since its source is still asserting. Register access goes through
`EventIo`, in the capsule MkAcpiPort.

## Embedded controller

`ec::read` and `ec::write` move one byte of the address space of the EC through
its data and command ports, waiting for IBF to clear before each byte in
and for OBF before each byte out (12.3), a second at most. `pending` and
`query` read SCI_EVT and issue QR_EC. The ports come from the ECDT
(`parse_ecdt`, so EC fields work before the _REG of the EC) or the EC device
_CRS (`ec_ports`); `query_methods` finds its _Qxx. The GPE of the EC is armed
with `Events::arm_native` and served by the caller (`Dispatch::Native`) as
an edge event.
