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

## Parts

- [Platform devices: the embedded controller, batteries, buttons, the lid and thermal zones](docs/platform.md)
- [Processors, soft-off, hardware errors, displays, hotkeys and platform controllers](docs/processors.md)
- [Hot plug and docking, and native PCI Express hot plug](docs/hotplug.md)
- [The release build](docs/release.md)
- [The microkernel contract and authority](docs/microkernel.md)
- [The interface contract: the port, who may ask what, and ops 1 to 7](docs/interface.md)
- [The interface contract: SERIAL and DEVICE_POWER](docs/serial_power.md)
- [The interface contract: legacy devices, properties, GPIO events, time, quirks, holders, PCI firmware and SMBIOS](docs/interface_platform.md)
- [What the capsule publishes to the kernel at start](docs/published.md)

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
