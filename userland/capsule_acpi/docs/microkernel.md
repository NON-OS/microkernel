# capsule_acpi: the microkernel contract and authority

This page covers how the kernel measures the tables the capsule is handed, the
grant rule for every register it touches, the two parts of start, and the
capabilities it holds.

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

Start runs in two parts. The first publish pass (`userland/capsule_acpi/src/boot/first.rs`):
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
