# Architecture helpers: boot and platform

The `src/arch` helpers for what the firmware and loader handed over, PCI windows and interrupt sources, memory types and the boot checks, with their callers; part of [Architecture helpers](arch-helpers.md) in [The kernel](README.md).

## What the firmware handed over

| Helper | x86_64 | aarch64 and riscv64 | Called from |
|---|---|---|---|
| `early_screen` | The firmware framebuffer through the identity mapping of the loader, while it lasts ([`src/arch/early_screen.rs:25-30`](../../src/arch/early_screen.rs#L25-L30 "identity mapping")) | `None`: no loader there maps a framebuffer for the kernel ([`src/arch/early_screen.rs:32-33`](../../src/arch/early_screen.rs#L32-L33 "None")) | The boot log screen, when the kernel framebuffer is not up yet ([`src/sys/boot_log/screen.rs:28-32`](../../src/sys/boot_log/screen.rs#L28-L32 "early_screen")) |
| `firmware_entropy` | `None`: x86_64 seeds from the loader handoff on its own entry path ([`src/arch/firmware_entropy.rs:22-29`](../../src/arch/firmware_entropy.rs#L22-L29 "None")) | The device tree `/chosen` `rng-seed`, condensed to 32 bytes, taken once ([`src/arch/firmware_entropy.rs:20-26`](../../src/arch/firmware_entropy.rs#L20-L26 "rng-seed")) | Core service init, which feeds it to the random number generator and stops the boot if the seed is refused ([`src/kernel_core/init/entry/init_core_services.rs:39-43`](../../src/kernel_core/init/entry/init_core_services.rs#L39-L43 "firmware_entropy")) |
| `acpi_table_address` | The physical address of the ACPI table with the given 4 byte signature ([`src/arch/firmware_table.rs:25-30`](../../src/arch/firmware_table.rs#L25-L30 "acpi_table_address")) | `None`: a board describes itself in its device tree ([`src/arch/firmware_table.rs:31-35`](../../src/arch/firmware_table.rs#L31-L35 "None")) | The TPM transport, for the `TPM2` table ([`src/security/tpm/transport/acpi.rs:31`](../../src/security/tpm/transport/acpi.rs#L31 "TPM2")) |
| `init_boot_memory` | Sets up kernel memory from the boot handoff through `init_memory` ([`src/arch/init_boot_memory.rs:20-22`](../../src/arch/init_boot_memory.rs#L20-L22 "init_memory")) | Nothing here: those architectures do it on their own entry paths ([`src/arch/init_boot_memory.rs:17-18`](../../src/arch/init_boot_memory.rs#L17-L18 "entry paths")) | The arch memory init step, for an x86_64 handoff ([`src/kernel_core/init/entry/init_arch_memory_and_framebuffer.rs:28-29`](../../src/kernel_core/init/entry/init_arch_memory_and_framebuffer.rs#L28-L29 "init_boot_memory")) |

`firmware_table` also mounts `acpi_devices.rs` as `devices`: the devices the ACPI namespace describes that PCI does not enumerate ([`src/arch/firmware_table.rs:21-23`](../../src/arch/firmware_table.rs#L21-L23 "devices")), the Intel LPSS I2C hosts, the HID-over-I2C devices on them and their GPIO communities ([`src/arch/acpi_devices.rs:17-21`](../../src/arch/acpi_devices.rs#L17-L21 "LPSS")).

## The device table and PCI

| Helper | What it does | Called from |
|---|---|---|
| `remap_pci_windows` | On aarch64, re-points the PCI config and I/O windows at kernel-half mappings once paging is up; the boot map identity maps them, and bringing up the unified address space clears the low half ([`src/arch/remap_pci_windows.rs:17-34`](../../src/arch/remap_pci_windows.rs#L17-L34 "remap_pci_windows")). A PC reaches config space through the 0xCF8 and 0xCFC port pair, so x86_64 has nothing to remap ([`src/arch/remap_pci_windows.rs:26-29`](../../src/arch/remap_pci_windows.rs#L26-L29 "0xCF8")). | The platform baseline, once, before the PCI scan ([`src/kernel_core/init/platform/baseline.rs:39-46`](../../src/kernel_core/init/platform/baseline.rs#L39-L46 "remap_pci_windows")) |
| `pci_intx_source` | The INTx source of a PCI function: the interrupt line of config space on x86_64 and riscv64, the device tree `interrupt-map` route on aarch64, 0 for a pin the tree does not wire ([`src/arch/pci_intx_source.rs:22-39`](../../src/arch/pci_intx_source.rs#L22-L39 "pci_intx_source")) | The broker, as `irq_source` of each PCI record ([`src/hardware/broker/table/pci_record.rs:48`](../../src/hardware/broker/table/pci_record.rs#L48 "pci_intx_source")) |
| `publish_described_devices` | Hands the broker the devices firmware describes rather than a bus enumerates and returns how many it took: the device tree on aarch64, 0 elsewhere; x86_64 ACPI devices the broker registers itself ([`src/arch/publish_described_devices.rs:20-31`](../../src/arch/publish_described_devices.rs#L20-L31 "publish_described_devices")) | Broker init, right after the PCI table, which replaces whatever was there ([`src/kernel_core/init/platform/hardware_broker.rs:31-33`](../../src/kernel_core/init/platform/hardware_broker.rs#L31-L33 "publish_described_devices")) |
| `report_hypervisor` | Names the hypervisor in the boot log: x86_64 reads the CPUID hypervisor leaves and settles the rest from the PCI table; other targets do nothing ([`src/arch/report_hypervisor.rs:19-30`](../../src/arch/report_hypervisor.rs#L19-L30 "report_hypervisor")) | The platform baseline, after the device table ([`src/kernel_core/init/platform/baseline.rs:61-63`](../../src/kernel_core/init/platform/baseline.rs#L61-L63 "report_hypervisor")) |

On aarch64 the zero source makes the broker refuse any interrupt bind for that function rather than guess a line ([`src/arch/pci_intx_source.rs:25-27`](../../src/arch/pci_intx_source.rs#L25-L27 "refuses")).

## Memory types and image holes

`write_combining_ready` says whether a page can be mapped write-combining. x86_64 programs a PAT entry for it on every CPU and answers from that; aarch64 answers true, its MAIR_EL1 naming Normal Non-cacheable memory on every CPU; riscv64 answers false, so a write-combining request falls back to uncached ([`src/arch/write_combining.rs:17-33`](../../src/arch/write_combining.rs#L17-L33 "write_combining_ready")). Its callers:

- the broker MMIO map, for the cache type of a BAR window ([`src/hardware/broker/mmio/map.rs:56`](../../src/hardware/broker/mmio/map.rs#L56 "write_combining_ready"));
- the broker DMA log line, which says what a grant was mapped as ([`src/hardware/broker/dma/cache.rs:30-32`](../../src/hardware/broker/dma/cache.rs#L30-L32 "write_combining_ready"));
- the user MMIO and DMA coherent mappers ([`src/memory/paging/manager/api/mapping/map_user_mmio.rs:48`](../../src/memory/paging/manager/api/mapping/map_user_mmio.rs#L48 "write_combining_ready"), [`src/memory/paging/manager/api/mapping/map_user_dma_coherent.rs:50`](../../src/memory/paging/manager/api/mapping/map_user_dma_coherent.rs#L50 "write_combining_ready")).

`deliberately_unmapped(va)` is true when nothing should map `va`: on x86_64 the stack guard pages, on other targets never ([`src/arch/image_holes.rs:25-37`](../../src/arch/image_holes.rs#L25-L37 "deliberately_unmapped")). The section permission check skips those pages instead of reporting them as holes ([`src/memory/hardening/manager/verify/section_perms.rs:66`](../../src/memory/hardening/manager/verify/section_perms.rs#L66 "deliberately_unmapped")). The answer comes from the architecture because the guards are a fact of its stack layout ([`src/arch/image_holes.rs:19-23`](../../src/arch/image_holes.rs#L19-L23 "stack guards")).

## The CPU protection floor

`umip_warning(release)` reads the MMU protection flags on x86_64. It returns the refusal reason when the flags fail the release floor, and otherwise whether UMIP is off ([`src/arch/umip_warning.rs:19-28`](../../src/arch/umip_warning.rs#L19-L28 "umip_warning")). Other architectures apply their CPU restrictions during their own bring-up and return `Ok(false)` ([`src/arch/umip_warning.rs:30-34`](../../src/arch/umip_warning.rs#L30-L34 "Ok(false)")).

The protection step calls it for an x86_64 handoff only, with `release` set in a `nonos-release` build or a `nonos-production` build without `nonos-dev-attest`. A refusal is fatal; a missing UMIP logs `CPU protection: UMIP unavailable` and the boot goes on ([`src/kernel_core/init/entry/init_vm_and_protection.rs:55-68`](../../src/kernel_core/init/entry/init_vm_and_protection.rs#L55-L68 "UMIP unavailable")).
