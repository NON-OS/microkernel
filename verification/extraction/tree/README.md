# `tree`: generated extraction crates

Generated: do not edit. `tools/extraction/closure_crate.py` writes every crate here: one crate per kernel file, with the modules it refers to placed at their kernel paths, and the functions of the file forwarded from the crate root. Each includes the kernel source by `#[path]`, so Charon reads the MIR rustc compiles for the kernel, and Aeneas writes the Lean beside the proofs in `verification/extraction/lean`.

| | |
|---|---|
| Crates | 107, listed in `verification/extraction/crates.json` |
| With a refinement theorem | 107 |
| Add a crate | `python3 tools/extraction/closure_crate.py src/PATH/FILE.rs NAME` |
| Drift check | `python3 tools/extraction/regen.py` |
| This page | `python3 tools/extraction/family_readme.py` |

The drift check rebuilds each crate and fails when its Lean differs from the committed Lean: a kernel change that alters extracted code is looked at before the proofs are trusted again. A crate with no theorem below is held to that check alone.

## Proved

| Crate | Kernel source | Lean | Proved in |
|---|---|---|---|
| `iommu_regs_window` | `src/arch/x86_64/iommu/regs/window.rs` | `NonosExtraction.IommuRegsWindow` | `IommuRegsWindowRefinement` |
| `layout_stack_slots` | `src/memory/layout/manager/stack_slots.rs` | `NonosExtraction.LayoutStackSlots` | `LayoutStackSlotsRefinement` |
| `usercopy_walk_leaf` | `src/usercopy/walk/leaf.rs` | `NonosExtraction.UsercopyWalkLeaf` | `UsercopyWalkLeafRefinement` |
| `syscall_microkernel_battery` | `src/syscall/microkernel/battery.rs` | `SyscallMicrokernelBattery` | `SyscallMicrokernelBatteryRefinement` |
| `syscall_microkernel_pio_unsupported` | `src/syscall/microkernel/pio/unsupported.rs` | `NonosExtraction.SyscallMicrokernelPioUnsupported` | `SyscallMicrokernelPioUnsupportedRefinement` |
| `capabilities_token_types_construct` | `src/capabilities/token/types/construct.rs` | `NonosExtraction.CapabilitiesTokenTypesConstruct` | `CapabilitiesTokenTypesConstructRefinement` |
| `memory_paging_constants_align_funcs` | `src/memory/paging/constants/align_funcs.rs` | `MemoryPagingConstantsAlignFuncs` | `MemoryPagingConstantsAlignFuncsRefinement` |
| `memory_paging_constants_index_funcs` | `src/memory/paging/constants/index_funcs.rs` | `NonosExtraction.MemoryPagingConstantsIndexFuncs` | `MemoryPagingConstantsIndexFuncsRefinement` |
| `memory_paging_constants_pte_funcs` | `src/memory/paging/constants/pte_funcs.rs` | `NonosExtraction.MemoryPagingConstantsPteFuncs` | `MemoryPagingConstantsPteFuncsRefinement` |
| `memory_paging_error_impls_recover` | `src/memory/paging/error/impls_recover.rs` | `NonosExtraction.MemoryPagingErrorImplsRecover` | `MemoryPagingErrorImplsRecoverRefinement` |
| `memory_paging_types_page_size` | `src/memory/paging/types/page_size.rs` | `NonosExtraction.MemoryPagingTypesPageSize` | `MemoryPagingTypesPageSizeRefinement` |
| `paging_types_permissions_convert` | `src/memory/paging/types/permissions/convert.rs` | `NonosExtraction.PagingTypesPermissionsConvert` | `PagingTypesPermissionsConvertRefinement` |
| `paging_types_permissions_flags` | `src/memory/paging/types/permissions/flags.rs` | `NonosExtraction.PagingTypesPermissionsFlags` | `PagingTypesPermissionsFlagsRefinement` |
| `security_attest_registry_entry` | `src/security/attest_registry/entry.rs` | `NonosExtraction.SecurityAttestRegistryEntry` | `SecurityAttestRegistryEntryRefinement` |
| `security_boot_secure_boot_types` | `src/security/boot/secure_boot/types.rs` | `NonosExtraction.SecurityBootSecureBootTypes` | `SecurityBootSecureBootTypesRefinement` |
| `security_capsule_attest_proved` | `src/security/capsule_attest/proved.rs` | `NonosExtraction.SecurityCapsuleAttestProved` | `SecurityCapsuleAttestProvedRefinement` |
| `security_capsule_manifest_schema_endpoint` | `src/security/capsule_manifest/schema/endpoint.rs` | `NonosExtraction.SecurityCapsuleManifestSchemaEndpoint` | `SecurityCapsuleManifestSchemaEndpointRefinement` |
| `scheduler_task_types_affinity` | `src/process/scheduler/task/types/affinity.rs` | `NonosExtraction.SchedulerTaskTypesAffinity` | `SchedulerTaskTypesAffinityRefinement` |
| `memory_buddy_alloc_constants_helpers` | `src/memory/buddy_alloc/constants/helpers.rs` | `NonosExtraction.MemoryBuddyAllocConstantsHelpers` | `MemoryBuddyAllocConstantsHelpersRefinement` |
| `memory_buddy_alloc_stats_query` | `src/memory/buddy_alloc/stats/query.rs` | `MemoryBuddyAllocStatsQuery` | `MemoryBuddyAllocStatsQueryRefinement` |
| `memory_buddy_alloc_stats_record` | `src/memory/buddy_alloc/stats/record.rs` | `MemoryBuddyAllocStatsRecord` | `MemoryBuddyAllocStatsRecordRefinement` |
| `memory_frame_alloc_types_range` | `src/memory/frame_alloc/types/range.rs` | `NonosExtraction.MemoryFrameAllocTypesRange` | `MemoryFrameAllocTypesRangeRefinement` |
| `memory_hardening_stats_record` | `src/memory/hardening/stats/record.rs` | `MemoryHardeningStatsRecord` | `MemoryHardeningStatsRecordRefinement` |
| `memory_hardening_stats_query` | `src/memory/hardening/stats/query.rs` | `MemoryHardeningStatsQuery` | `MemoryHardeningStatsQueryRefinement` |
| `memory_heap_types_header` | `src/memory/heap/types/header.rs` | `NonosExtraction.MemoryHeapTypesHeader` | `MemoryHeapTypesHeaderRefinement` |
| `memory_layout_manager_address` | `src/memory/layout/manager/address.rs` | `NonosExtraction.MemoryLayoutManagerAddress` | `MemoryLayoutManagerAddressRefinement` |
| `memory_layout_types_region` | `src/memory/layout/types/region.rs` | `NonosExtraction.MemoryLayoutTypesRegion` | `MemoryLayoutTypesRegionRefinement` |
| `memory_layout_types_section` | `src/memory/layout/types/section.rs` | `NonosExtraction.MemoryLayoutTypesSection` | `MemoryLayoutTypesSectionRefinement` |
| `memory_mmio_stats_query` | `src/memory/mmio/stats/query.rs` | `MemoryMmioStatsQuery` | `MemoryMmioStatsQueryRefinement` |
| `memory_mmio_stats_record` | `src/memory/mmio/stats/record.rs` | `MemoryMmioStatsRecord` | `MemoryMmioStatsRecordRefinement` |
| `memory_mmu_constants_helpers` | `src/memory/mmu/constants/helpers.rs` | `NonosExtraction.MemoryMmuConstantsHelpers` | `MemoryMmuConstantsHelpersRefinement` |
| `memory_mmio_types_flags` | `src/memory/mmio/types/flags.rs` | `NonosExtraction.MemoryMmioTypesFlags` | `MemoryMmioTypesFlagsRefinement` |
| `memory_mmu_types_permissions_impl` | `src/memory/mmu/types/permissions_impl.rs` | `NonosExtraction.MemoryMmuTypesPermissionsImpl` | `MemoryMmuTypesPermissionsImplRefinement` |
| `memory_mmu_types_pte_decode` | `src/memory/mmu/types/pte_decode.rs` | `NonosExtraction.MemoryMmuTypesPteDecode` | `MemoryMmuTypesPteDecodeRefinement`, `TypesPteRefinement` |
| `memory_page_info_types_flags` | `src/memory/page_info/types/flags.rs` | `NonosExtraction.MemoryPageInfoTypesFlags` | `MemoryPageInfoTypesFlagsRefinement` |
| `memory_phys_bitmap_index` | `src/memory/phys/bitmap/index.rs` | `NonosExtraction.MemoryPhysBitmapIndex` | `MemoryPhysBitmapIndexRefinement` |
| `memory_phys_types_frame` | `src/memory/phys/types/frame.rs` | `NonosExtraction.MemoryPhysTypesFrame` | `MemoryPhysTypesFrameRefinement` |
| `crypto_util_bigint_constructors` | `src/crypto/util/bigint/constructors.rs` | `NonosExtraction.CryptoUtilBigintConstructors` | `CryptoUtilBigintConstructorsRefinement` |
| `fs_blockfs_header_lba` | `src/fs/blockfs/header_lba.rs` | `NonosExtraction.FsBlockfsHeaderLba` | `BlockfsHeaderRingRefinement`, `FsBlockfsHeaderLbaRefinement` |
| `hardware_broker_pio_absent` | `src/hardware/broker/pio_absent.rs` | `NonosExtraction.HardwareBrokerPioAbsent` | `HardwareBrokerPioAbsentRefinement` |
| `drivers_pci_stats_getters` | `src/drivers/pci/stats/getters.rs` | `DriversPciStatsGetters` | `DriversPciStatsGettersRefinement` |
| `drivers_pci_stats_device_class` | `src/drivers/pci/stats/device_class.rs` | `NonosExtraction.DriversPciStatsDeviceClass` | `DriversPciStatsDeviceClassRefinement` |
| `drivers_pci_stats_pci_stats` | `src/drivers/pci/stats/pci_stats.rs` | `DriversPciStatsPciStats` | `DriversPciStatsPciStatsRefinement` |
| `drivers_pci_stats_record` | `src/drivers/pci/stats/record.rs` | `DriversPciStatsRecord` | `DriversPciStatsRecordRefinement` |
| `drivers_pci_types_address` | `src/drivers/pci/types/address.rs` | `NonosExtraction.DriversPciTypesAddress` | `DriversPciTypesAddressRefinement` |
| `drivers_pci_types_header` | `src/drivers/pci/types/header.rs` | `NonosExtraction.DriversPciTypesHeader` | `DriversPciTypesHeaderRefinement` |
| `drivers_pci_types_bar` | `src/drivers/pci/types/bar.rs` | `NonosExtraction.DriversPciTypesBar` | `DriversPciTypesBarRefinement` |
| `drivers_pci_types_msi` | `src/drivers/pci/types/msi.rs` | `NonosExtraction.DriversPciTypesMsi` | `DriversPciTypesMsiRefinement`, `MsiMessageRefinement`, `MsixVectorCountRefinement` |
| `asymmetric_ed25519_point_scalarmult` | `src/crypto/asymmetric/ed25519/point/scalarmult.rs` | `NonosExtraction.AsymmetricEd25519PointScalarmult` | `AsymmetricEd25519PointScalarmultRefinement` |
| `asymmetric_ed25519_point_types` | `src/crypto/asymmetric/ed25519/point/types.rs` | `NonosExtraction.AsymmetricEd25519PointTypes` | `AsymmetricEd25519PointTypesRefinement` |
| `crypto_symmetric_aes_core` | `src/crypto/symmetric/aes/core.rs` | `NonosExtraction.CryptoSymmetricAesCore` | `CryptoSymmetricAesCoreRefinement` |
| `x86_64_acpi_data_acpi_data_new` | `src/arch/x86_64/acpi/data/acpi_data_new.rs` | `NonosExtraction.X8664AcpiDataAcpiDataNew` | `X8664AcpiDataAcpiDataNewRefinement` |
| `acpi_tables_fadt_fadt_addresses` | `src/arch/x86_64/acpi/tables/fadt/fadt_addresses.rs` | `NonosExtraction.AcpiTablesFadtFadtAddresses` | `AcpiTablesFadtFadtAddressesRefinement` |
| `acpi_tables_fadt_fadt_boot` | `src/arch/x86_64/acpi/tables/fadt/fadt_boot.rs` | `NonosExtraction.AcpiTablesFadtFadtBoot` | `AcpiTablesFadtFadtBootRefinement` |
| `acpi_tables_hpet_table` | `src/arch/x86_64/acpi/tables/hpet/table.rs` | `NonosExtraction.AcpiTablesHpetTable` | `AcpiTablesHpetTableRefinement` |
| `acpi_tables_fadt_fadt_methods` | `src/arch/x86_64/acpi/tables/fadt/fadt_methods.rs` | `NonosExtraction.AcpiTablesFadtFadtMethods` | `AcpiTablesFadtFadtMethodsRefinement` |
| `acpi_tables_madt_interrupt` | `src/arch/x86_64/acpi/tables/madt/interrupt.rs` | `NonosExtraction.AcpiTablesMadtInterrupt` | `AcpiTablesMadtInterruptRefinement` |
| `acpi_tables_madt_header` | `src/arch/x86_64/acpi/tables/madt/header.rs` | `NonosExtraction.AcpiTablesMadtHeader` | `AcpiTablesMadtHeaderRefinement` |
| `acpi_tables_madt_local_apic_entry` | `src/arch/x86_64/acpi/tables/madt/local_apic_entry.rs` | `NonosExtraction.AcpiTablesMadtLocalApicEntry` | `AcpiTablesMadtLocalApicEntryRefinement` |
| `acpi_tables_madt_io_apic` | `src/arch/x86_64/acpi/tables/madt/io_apic.rs` | `NonosExtraction.AcpiTablesMadtIoApic` | `AcpiTablesMadtIoApicRefinement` |
| `acpi_tables_madt_local_apic_nmi` | `src/arch/x86_64/acpi/tables/madt/local_apic_nmi.rs` | `NonosExtraction.AcpiTablesMadtLocalApicNmi` | `AcpiTablesMadtLocalApicNmiRefinement` |
| `acpi_tables_madt_x2apic_local` | `src/arch/x86_64/acpi/tables/madt/x2apic_local.rs` | `NonosExtraction.AcpiTablesMadtX2apicLocal` | `AcpiTablesMadtX2apicLocalRefinement` |
| `acpi_tables_madt_x2apic_nmi` | `src/arch/x86_64/acpi/tables/madt/x2apic_nmi.rs` | `NonosExtraction.AcpiTablesMadtX2apicNmi` | `AcpiTablesMadtX2apicNmiRefinement` |
| `x86_64_acpi_tables_mcfg_types` | `src/arch/x86_64/acpi/tables/mcfg_types.rs` | `NonosExtraction.X8664AcpiTablesMcfgTypes` | `X8664AcpiTablesMcfgTypesRefinement` |
| `acpi_tables_sdt_generic_address` | `src/arch/x86_64/acpi/tables/sdt/generic_address.rs` | `NonosExtraction.AcpiTablesSdtGenericAddress` | `AcpiTablesSdtGenericAddressRefinement` |
| `acpi_tables_slit_neighbors` | `src/arch/x86_64/acpi/tables/slit/neighbors.rs` | `AcpiTablesSlitNeighbors` | `AcpiTablesSlitNeighborsRefinement` |
| `x86_64_acpi_tables_srat_types` | `src/arch/x86_64/acpi/tables/srat_types.rs` | `NonosExtraction.X8664AcpiTablesSratTypes` | `X8664AcpiTablesSratTypesRefinement` |
| `x86_64_cpu_features_types_new` | `src/arch/x86_64/cpu/features/types_new.rs` | `NonosExtraction.X8664CpuFeaturesTypesNew` | `X8664CpuFeaturesTypesNewRefinement` |
| `arch_x86_64_cpu_identification_types` | `src/arch/x86_64/cpu/identification_types.rs` | `NonosExtraction.ArchX8664CpuIdentificationTypes` | `ArchX8664CpuIdentificationTypesRefinement` |
| `arch_x86_64_gdt_entry_base` | `src/arch/x86_64/gdt/entry_base.rs` | `NonosExtraction.ArchX8664GdtEntryBase` | `ArchX8664GdtEntryBaseRefinement` |
| `arch_x86_64_gdt_entry_presets` | `src/arch/x86_64/gdt/entry_presets.rs` | `NonosExtraction.ArchX8664GdtEntryPresets` | `ArchX8664GdtEntryPresetsRefinement` |
| `arch_x86_64_gdt_tss_entry` | `src/arch/x86_64/gdt/tss_entry.rs` | `NonosExtraction.ArchX8664GdtTssEntry` | `ArchX8664GdtTssEntryRefinement` |
| `arch_x86_64_gdt_tss_struct` | `src/arch/x86_64/gdt/tss_struct.rs` | `NonosExtraction.ArchX8664GdtTssStruct` | `ArchX8664GdtTssStructRefinement` |
| `arch_x86_64_idt_entry_idt` | `src/arch/x86_64/idt/entry_idt.rs` | `NonosExtraction.ArchX8664IdtEntryIdt` | `ArchX8664IdtEntryIdtRefinement` |
| `x86_64_idt_ops_stats` | `src/arch/x86_64/idt/ops/stats.rs` | `X8664IdtOpsStats` | `X8664IdtOpsStatsRefinement` |
| `arch_x86_64_idt_table` | `src/arch/x86_64/idt/table.rs` | `NonosExtraction.ArchX8664IdtTable` | `ArchX8664IdtTableRefinement` |
| `interrupt_apic_idle_timer_halt_safe` | `src/arch/x86_64/interrupt/apic/idle_timer/halt_safe.rs` | `InterruptApicIdleTimerHaltSafe` | `InterruptApicIdleTimerHaltSafeRefinement` |
| `interrupt_ioapic_types_rte_ctor` | `src/arch/x86_64/interrupt/ioapic/types_rte/ctor.rs` | `NonosExtraction.InterruptIoapicTypesRteCtor` | `InterruptIoapicTypesRteCtorRefinement` |
| `x86_64_iommu_types_addr` | `src/arch/x86_64/iommu/types/addr.rs` | `NonosExtraction.X8664IommuTypesAddr` | `X8664IommuTypesAddrRefinement` |
| `arch_x86_64_multiboot_header` | `src/arch/x86_64/multiboot/header.rs` | `NonosExtraction.ArchX8664MultibootHeader` | `ArchX8664MultibootHeaderRefinement` |
| `arch_x86_64_multiboot_modules_types` | `src/arch/x86_64/multiboot/modules_types.rs` | `NonosExtraction.ArchX8664MultibootModulesTypes` | `ArchX8664MultibootModulesTypesRefinement` |
| `arch_x86_64_multiboot_structures_header` | `src/arch/x86_64/multiboot/structures_header.rs` | `NonosExtraction.ArchX8664MultibootStructuresHeader` | `ArchX8664MultibootStructuresHeaderRefinement` |
| `x86_64_time_pit_channel` | `src/arch/x86_64/time/pit/channel.rs` | `NonosExtraction.X8664TimePitChannel` | `X8664TimePitChannelRefinement` |
| `x86_64_time_pit_access` | `src/arch/x86_64/time/pit/access.rs` | `NonosExtraction.X8664TimePitAccess` | `X8664TimePitAccessRefinement` |
| `x86_64_time_pit_conversion` | `src/arch/x86_64/time/pit/conversion.rs` | `NonosExtraction.X8664TimePitConversion` | `X8664TimePitConversionRefinement` |
| `x86_64_time_pit_mode` | `src/arch/x86_64/time/pit/mode.rs` | `NonosExtraction.X8664TimePitMode` | `X8664TimePitModeRefinement` |
| `time_rtc_types_alarm` | `src/arch/x86_64/time/rtc/types/alarm.rs` | `NonosExtraction.TimeRtcTypesAlarm` | `TimeRtcTypesAlarmRefinement` |
| `time_rtc_types_time` | `src/arch/x86_64/time/rtc/types/time.rs` | `NonosExtraction.TimeRtcTypesTime` | `TimeRtcTypesTimeRefinement` |
| `x86_64_time_rtc_unix` | `src/arch/x86_64/time/rtc/unix.rs` | `NonosExtraction.X8664TimeRtcUnix` | `RtcCalendarRefinement`, `X8664TimeRtcUnixRefinement` |
| `x86_64_uefi_types_guid` | `src/arch/x86_64/uefi/types/guid.rs` | `NonosExtraction.X8664UefiTypesGuid` | `X8664UefiTypesGuidRefinement` |
| `x86_64_uefi_signature_types` | `src/arch/x86_64/uefi/signature/types.rs` | `X8664UefiSignatureTypes` | `X8664UefiSignatureTypesRefinement` |
| `x86_64_uefi_variable_iterator` | `src/arch/x86_64/uefi/variable/iterator.rs` | `NonosExtraction.X8664UefiVariableIterator` | `X8664UefiVariableIteratorRefinement` |
| `x86_64_uefi_variable_variable` | `src/arch/x86_64/uefi/variable/variable.rs` | `X8664UefiVariableVariable` | `X8664UefiVariableVariableRefinement` |
| `interrupts_handlers_irq_syscall` | `src/interrupts/handlers/irq/syscall.rs` | `InterruptsHandlersIrqSyscall` | `InterruptsHandlersIrqSyscallRefinement` |
| `interrupts_stats_query` | `src/interrupts/stats/query.rs` | `InterruptsStatsQuery` | `InterruptsStatsQueryRefinement` |
| `services_caps_types` | `src/services/caps/types.rs` | `NonosExtraction.ServicesCapsTypes` | `ServicesCapsTypesRefinement` |
| `services_lifecycle_state_respawn` | `src/services/lifecycle/state/respawn.rs` | `ServicesLifecycleStateRespawn` | `RespawnDecideRefinement`, `ServicesLifecycleStateRespawnRefinement` |
| `init_spawn_plan_desktop_fleet_spawn_gui_core` | `src/userspace/init/spawn_plan/desktop_fleet/spawn_gui_core.rs` | `NonosExtraction.InitSpawnPlanDesktopFleetSpawnGuiCore` | `InitSpawnPlanDesktopFleetSpawnGuiCoreRefinement` |
| `arch_aarch64_fpu_slot` | `src/arch/aarch64/fpu/slot.rs` | `NonosExtraction.ArchAarch64FpuSlot` | `ArchAarch64FpuSlotRefinement` |
| `fdt_find_timer_intid` | `src/arch/fdt/irq/gic.rs` | `FdtFindTimerIntid` | `FdtFindTimerIntidRefinement` |
| `riscv64_boot_hart_id_store` | `src/arch/riscv64/boot/hart_id/store.rs` | `Riscv64BootHartIdStore` | `Riscv64BootHartIdStoreRefinement` |
| `riscv64_cpu_caps_query` | `src/arch/riscv64/cpu/caps/query.rs` | `Riscv64CpuCapsQuery` | `Riscv64CpuCapsQueryRefinement` |
| `riscv64_cpu_extensions_query` | `src/arch/riscv64/cpu/extensions/query.rs` | `Riscv64CpuExtensionsQuery` | `Riscv64CpuExtensionsQueryRefinement` |
| `arch_riscv64_fpu_slot` | `src/arch/riscv64/fpu/slot.rs` | `NonosExtraction.ArchRiscv64FpuSlot` | `ArchRiscv64FpuSlotRefinement` |
| `riscv64_sbi_extensions_extension` | `src/arch/riscv64/sbi/extensions/extension.rs` | `NonosExtraction.Riscv64SbiExtensionsExtension` | `Riscv64SbiExtensionsExtensionRefinement` |
| `boot_handoff_types_framebuffer` | `src/boot/handoff/types/framebuffer.rs` | `NonosExtraction.BootHandoffTypesFramebuffer` | `BootHandoffTypesFramebufferRefinement` |
| `sys_timer_tsc_convert` | `src/sys/timer/tsc/convert.rs` | `SysTimerTscConvert` | `SysTimerTscConvertRefinement`, `TscScaleRefinement` |
