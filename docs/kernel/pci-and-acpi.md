# PCI and ACPI

How the NONOS kernel learns what hardware a machine has on x86_64: which ACPI tables it reads and what it takes from each, how it scans PCI and reaches configuration space, and what it leaves alone.

## Order at boot

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    A[init_acpi_tables] --> B["bus::pci::init"]
    B --> C[assign_unassigned]
    C --> D[seed_hardware_broker]
    D --> E[init_dma_protection]
    E --> F[init_broker_irq_routing]
```

`init_core_systems` reads the ACPI tables with `init_acpi_tables`, scans PCI with `bus::pci::init`, then runs the platform baseline ([`src/boot/main/core_init/init_core_systems.rs:67-74`](../../src/boot/main/core_init/init_core_systems.rs#L67-L74 "microkernel_init")). The baseline maps the PCI windows again, assigns any BAR firmware left empty with `assign_unassigned`, and fills the [hardware broker](hardware-broker.md) table with `seed_hardware_broker` ([`src/kernel_core/init/platform/baseline.rs:60-67`](../../src/kernel_core/init/platform/baseline.rs#L60-L67 "seed_hardware_broker")). Later `microkernel_init` brings the IOMMU up with `init_dma_protection` once paging exists ([`src/kernel_core/init/entry/microkernel_init.rs:58-61`](../../src/kernel_core/init/entry/microkernel_init.rs#L58-L61 "init_dma_protection")), and `init_device_routing` programs the interrupt routes with `init_broker_irq_routing` before any [capsule](../overview/glossary-boot-root-record.md#capsule) starts ([`src/kernel_core/init/entry/init_runtime.rs:37-47`](../../src/kernel_core/init/entry/init_runtime.rs#L37-L47 "init_broker_irq_routing")).

## Finding the tables

`init_acpi_tables` takes the RSDP address from the [boot handoff](../overview/glossary-amnesic-boot.md#boot-handoff) when there is one and prints `[NONOS] ACPI tables parsed` or `[NONOS] ACPI init failed; legacy fallbacks engaged` ([`src/boot/main/core_init/acpi_tables.rs:23-37`](../../src/boot/main/core_init/acpi_tables.rs#L23-L37 "init_acpi_tables")). Without a handoff address, or when nothing valid sits at it, `find_rsdp` searches the EBDA and then the BIOS ROM range ([`src/arch/x86_64/acpi/parser/rsdp.rs:29-55`](../../src/arch/x86_64/acpi/parser/rsdp.rs#L29-L55 "find_rsdp")).

`init` reads the XSDT with `parse_xsdt` when the RSDP has one and falls back to `parse_rsdt` only when there is no XSDT or it cannot be read ([`src/arch/x86_64/acpi/parser/init.rs:53`](../../src/arch/x86_64/acpi/parser/init.rs#L53 "parse_rsdt"); the order is [`src/arch/x86_64/acpi/parser/root_pick.rs:34`](../../src/arch/x86_64/acpi/parser/root_pick.rs#L34 "pick")). A missing or unreadable FADT fails the whole parse in `parse_fadt`; the other tables are optional ([`src/arch/x86_64/acpi/parser/init.rs:64-73`](../../src/arch/x86_64/acpi/parser/init.rs#L64-L73 "parse_fadt")).

## What each table gives

| Table | What the kernel takes | Used for |
|---|---|---|
| FADT | PM profile, SCI interrupt, the 8042 flag, PM1 and GPE blocks, the PM timer, the reset register, the sleep registers | power button, reset, sleep, timer calibration |
| MADT | local APIC address, the legacy PIC flag, entries of types 0, 1, 2, 4, 5, 9 and 10 | CPUs, IO-APIC routes, NMI lines |
| MCFG | the ECAM base and bus range of each segment | read only access to the extended config space of segment 0, for AER reports |
| DMAR | the register base and device scope of each segment 0 remapping unit | VT-d |
| IVRS | the AMD IOMMU bases and the requester ids they cover | taking AMD-Vi units back from firmware |
| HPET | the HPET base address | timers |
| SRAT | memory and processor affinity | recorded |
| TPM2 | the TPM control area | the TPM driver |
| DSDT and SSDTs | AML for `\_S5`, power devices, I2C and GPIO controllers | soft off, the power button, the touchpad and its controllers |

The sources, one per table:

- The FADT fields are the ones in `FadtInfo` ([`src/arch/x86_64/acpi/hw/fadt_decode.rs:89-123`](../../src/arch/x86_64/acpi/hw/fadt_decode.rs#L89-L123 "FadtInfo")). A bad checksum is warned about and the table used anyway, as `parse_fadt` does, because refusing it would leave a laptop with no power control ([`src/arch/x86_64/acpi/parser/fadt.rs:53-71`](../../src/arch/x86_64/acpi/parser/fadt.rs#L53-L71 "parse_fadt")). The TSC rate is measured against the PM timer when nothing better gave it, in `calibrate_against_pm_timer` ([`src/boot/main/core_init/acpi_tables.rs:46-62`](../../src/boot/main/core_init/acpi_tables.rs#L46-L62 "calibrate_against_pm_timer")).
- `parse_madt` reads the entry types listed in the table by `entry_type` and skips every other type ([`src/arch/x86_64/acpi/parser/madt/parse.rs:30-38`](../../src/arch/x86_64/acpi/parser/madt/parse.rs#L30-L38 "parse_madt")). `init_from_acpi` turns its IO-APICs, overrides and NMI entries into the interrupt routes ([`src/arch/x86_64/interrupt/ioapic/init_from_acpi.rs:28-65`](../../src/arch/x86_64/interrupt/ioapic/init_from_acpi.rs#L28-L65 "init_from_acpi")).
- `parse_mcfg` drops an entry with an inverted bus range or a zero base, as Linux does ([`src/arch/x86_64/acpi/parser/other/mcfg.rs:27-37`](../../src/arch/x86_64/acpi/parser/other/mcfg.rs#L27-L37 "parse_mcfg")).
- `parse_dmar` checks the checksum of the table, keeps at most 8 segment 0 units with their scopes and counts the units on other segments ([`src/arch/x86_64/acpi/parser/other/dmar.rs:41-77`](../../src/arch/x86_64/acpi/parser/other/dmar.rs#L41-L77 "parse_dmar")). Only DRHD structures are read; the other DMAR structure types are skipped.
- `parse_ivrs` checks the checksum and reads at most `MAX_IVRS_BYTES`, 64 KiB, of the table ([`src/arch/x86_64/acpi/parser/other/ivrs.rs:29-70`](../../src/arch/x86_64/acpi/parser/other/ivrs.rs#L29-L70 "MAX_IVRS_BYTES")).
- A table the hardware broker copies out of firmware memory (`copy_table`, `src/hardware/broker/acpi/tables.rs`) passes `verify` (`src/hardware/broker/acpi/table_check.rs`) before it is returned. On the extracted code, a table `verify` accepts is at least its minimum header long (8 bytes for `FACS`, 36 for any other), starts with the signature asked for, declares its own length and is at most 4 MiB, and every table but `FACS` sums to zero modulo 256 (`verify_spec`, `declared_length_spec`, `verification/extraction/lean/NonosExtraction/AcpiTableVerifyRefinement.lean`, `AcpiTableCheckRefinement.lean`).
- `parse_hpet` records the HPET base when the table is valid ([`src/arch/x86_64/acpi/parser/other/hpet.rs:25-30`](../../src/arch/x86_64/acpi/parser/other/hpet.rs#L25-L30 "parse_hpet")).
- The [TPM](../overview/glossary-stark-proof.md#tpm) driver looks the TPM2 table up by signature with `table_address` ([`src/arch/x86_64/acpi/parser/other/hpet.rs:25-30`](../../src/arch/x86_64/acpi/parser/other/hpet.rs#L25-L30 "parse_hpet")).
- `aml_blocks` returns the DSDT and every SSDT the root table listed ([`src/arch/x86_64/acpi/aml/tables.rs:94-112`](../../src/arch/x86_64/acpi/aml/tables.rs#L94-L112 "aml_blocks")). `init` reads `\_S5` from them once with `find_in_blocks`, while the heap and the tables are known to be intact, and warns when there is none, in which case soft off is not available ([`src/arch/x86_64/acpi/parser/init.rs:94-110`](../../src/arch/x86_64/acpi/parser/init.rs#L94-L110 "find_in_blocks")).

The kernel ignores every table not named above. The SLIT has a signature constant, `SIG_SLIT`, and types, but `init` never parses it ([`src/arch/x86_64/acpi/tables/mod.rs:69`](../../src/arch/x86_64/acpi/tables/mod.rs#L69 "SIG_SLIT")). MADT entry types other than the seven listed are skipped. The kernel has no AML interpreter: the scanner in `scan` reads the bytes for the objects above and never executes AML ([`src/arch/x86_64/acpi/aml/mod.rs:17-23`](../../src/arch/x86_64/acpi/aml/mod.rs#L17-L23 "never executes AML")).

## Scanning PCI

The kernel scans PCI twice at boot, with two pieces of code that serve different readers.

`bus::pci::init` walks buses 0 to 255, devices 0 to 31 and, for a multifunction device, functions 1 to 7, and keeps up to `MAX_DEVICES`, 256, functions ([`src/bus/pci/init.rs:21-64`](../../src/bus/pci/init.rs#L21-L64 "MAX_DEVICES")). It prints `[PCI] Found <n> devices`, then a line for each function whose class it has a name for, such as NVMe or xHCI. A second call does nothing, because `PCI_INIT` is already set. The VT-d bring-up reads this list through `enumerate_devices` to give every function a context entry ([`src/arch/x86_64/iommu/unit/bringup/assign.rs:36-59`](../../src/arch/x86_64/iommu/unit/bringup/assign.rs#L36-L59 "enumerate_devices")).

`enumerate_all_buses` in the PCI manager walks the same 256 buses with a full probe: IDs, class, header type, all six BARs, the capability list, MSI, MSI-X, power management and PCI Express information, in `probe_device` ([`src/drivers/pci/manager/probe.rs:30-65`](../../src/drivers/pci/manager/probe.rs#L30-L65 "probe_device")). It then adds the functions hidden behind any Intel VMD with `vmd::children` ([`src/drivers/pci/manager/probe.rs:30-41`](../../src/drivers/pci/manager/probe.rs#L30-L41 "probe_device")). `seed_hardware_broker` builds the broker device table from this second scan ([`src/kernel_core/init/platform/hardware_broker.rs:23-31`](../../src/kernel_core/init/platform/hardware_broker.rs#L23-L31 "seed_hardware_broker")). Both scans cover PCI segment 0 only; the private domain of a VMD is the one exception.

Between the two scans, `assign_unassigned` programs the BARs of endpoints firmware left at zero and skips bridges ([`src/bus/pci/assign/run.rs:41-69`](../../src/bus/pci/assign/run.rs#L41-L69 "assign_unassigned")), so the broker table records the addresses devices decode at. The module note says UEFI firmware on a PC assigns every BAR before the kernel runs, so `assign_unassigned` is expected to find nothing to do there; it exists for boards booted straight from a device tree ([`src/bus/pci/assign/run.rs:41-55`](../../src/bus/pci/assign/run.rs#L41-L55 "assign_unassigned")).

## Reaching configuration space

Config accesses go through one accessor that picks the transport: an ECAM window whenever one covers the bus, else the `0xCF8` and `0xCFC` port pair on a PC, which reaches segment 0 below offset `0x100` alone, else nothing, as `route` decides ([`src/drivers/pci/config/transport/route.rs:40-51`](../../src/drivers/pci/config/transport/route.rs#L40-L51 "route")). On 2026-12-20 only the aarch64 boot publishes a window ([`src/arch/aarch64/boot/pci_windows.rs:101`](../../src/arch/aarch64/boot/pci_windows.rs#L101 "publish")); the registry names the x86 MCFG and each VMD domain as producers too, but neither calls `publish` ([`src/drivers/pci/config/transport/ecam/registry.rs:17-21`](../../src/drivers/pci/config/transport/ecam/registry.rs#L17-L21 "MCFG")). So on x86_64 the kernel reaches config space through the port pair, which stops at offset `0xFF`. Above that, `read_extended32` reads offsets `0x100` to `0xFFF` through the MCFG window of segment 0, read only, and only after `trusted` has seen the first function return the same id through the window as through the ports ([`src/drivers/pci/config/extended.rs:62-74`](../../src/drivers/pci/config/extended.rs#L62-L74 "trusted")). The AER report at boot, `report_aer`, is its only user ([`src/bus/pci/aer/report.rs:32-41`](../../src/bus/pci/aer/report.rs#L32-L41 "report_aer")).

Functions behind an Intel VMD are the exception: the VMD module gives them a segment of their own and reaches their config space through the CFGBAR of the VMD. Those functions never interrupt and their drivers poll, and their DMA reaches the IOMMU under the requester id of the VMD itself, which `dma_requester` reports ([`src/drivers/pci/vmd/mod.rs:25-33`](../../src/drivers/pci/vmd/mod.rs#L25-L33 "dma_requester")). [VMD](../drivers/storage/vmd.md) has the details.

A [driver capsule](../overview/glossary-dma-pool.md#driver-capsule) never reaches config space directly. It reads and writes it through `MkPciConfigRead` and `MkPciConfigWrite`, which the hardware broker limits to the first 256 bytes and to a short list of writable bits; [Hardware broker](hardware-broker.md#pci-configuration) lists them.

## On other architectures

On aarch64 the same PCI code reaches config space through ECAM, from the window the board describes at boot, and the I2C and GPIO controllers come from the device tree instead of ACPI, which is why `seed_hardware_broker` calls `register_acpi_i2c` on x86_64 only ([`src/hardware/broker/acpi_i2c/register.rs:41-48`](../../src/hardware/broker/acpi_i2c/register.rs#L41-L48 "register_acpi_i2c")). Those builds are previews; see [aarch64](../architectures/aarch64.md).

## Tests

The [proof crate](../overview/glossary-peer-list.md#proof-crate) `userland/acpi_aml_proofs` compiles the AML scanner, the FADT decoder, the MADT CPU entries and the I2C and GPIO controller walks from the kernel sources (`userland/acpi_aml_proofs/src/arch/x86_64/acpi/aml/mod.rs`) and feeds them table bytes shaped as firmware writes them (`userland/acpi_aml_proofs/src/fixtures.rs`). It passed, 104 tests, on the host on 2026-12-21. `userland/kernel_proofs` compiles the AER decoder (`userland/kernel_proofs/src/aer_decode/mod.rs`) and the window arithmetic `assign_unassigned` places BARs with (`userland/kernel_proofs/src/bus/mod.rs`); it passed, 388 tests, in the same run.

## See also

- [Hardware broker](hardware-broker.md): the device table built from the scan.
- [IOMMU](iommu.md): what DMAR and IVRS are used for.
- [Timers](timers.md): the HPET and the PM timer.
- [Platform drivers](../drivers/platform.md): ACPI buttons, GPIO and pinctrl.
- [Boot handoff](boot-handoff.md): where the RSDP address comes from.
