# capsule_acpi: what is published to the kernel

This page covers the facts the capsule publishes to the kernel rather than
serves on its port: platform devices in _DEP order, port facts,
firmware-reserved ranges and proximity domains.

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
