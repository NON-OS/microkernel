# `sweep`: generated extraction crates

Generated: do not edit. `tools/extraction/sweep.py` writes every crate here: one crate per kernel file that names nothing else in the kernel, mirroring the file and forwarding its functions from the crate root. Each includes the kernel source by `#[path]`, so Charon reads the MIR rustc compiles for the kernel, and Aeneas writes the Lean beside the proofs in `verification/extraction/lean`.

| | |
|---|---|
| Crates | 220, listed in `verification/extraction/crates.json` |
| With a refinement theorem | 220 |
| Add a crate | `python3 tools/extraction/sweep.py src/PATH/FILE.rs ...` |
| Drift check | `python3 tools/extraction/regen.py` |
| This page | `python3 tools/extraction/family_readme.py` |

The drift check rebuilds each crate and fails when its Lean differs from the committed Lean: a kernel change that alters extracted code is looked at before the proofs are trusted again. A crate with no theorem below is held to that check alone.

## Proved

| Crate | Kernel source | Lean | Proved in |
|---|---|---|---|
| `memory_sanitization_types` | `src/security/hardening/memory_sanitization/types.rs` | `NonosExtraction.MemorySanitizationTypes` | `MemorySanitizationTypesRefinement` |
| `addr_phys` | `src/memory/addr/phys.rs` | `NonosExtraction.AddrPhys` | `AddrPhysRefinement` |
| `idt_entry_frame` | `src/arch/x86_64/idt/entry_frame.rs` | `NonosExtraction.IdtEntryFrame` | `IdtEntryFrameRefinement` |
| `process_mmap_va` | `src/process/mmap_va/` | `NonosExtraction.ProcessMmapVa` | `ProcessMmapVaRefinement` |
| `memory_stats` | `src/memory/stats.rs` | `MemoryStats` | `MemoryStatsRefinement` |
| `uefi_crc` | `src/arch/x86_64/uefi/crc.rs` | `NonosExtraction.UefiCrc` | `UefiCrcRefinement` |
| `descriptor_unsupported` | `src/arch/paging/descriptor/unsupported.rs` | `NonosExtraction.DescriptorUnsupported` | `DescriptorUnsupportedRefinement` |
| `microbench_sample` | `src/sys/microbench/sample.rs` | `NonosExtraction.MicrobenchSample` | `MicrobenchSampleRefinement` |
| `spectre_mitigations_cpuid` | `src/security/hardening/spectre_mitigations/cpuid.rs` | `NonosExtraction.SpectreMitigationsCpuid` | `SpectreMitigationsCpuidRefinement` |
| `addr_virt` | `src/memory/addr/virt.rs` | `NonosExtraction.AddrVirt` | `AddrVirtRefinement` |
| `types_ids` | `src/arch/x86_64/iommu/types/ids.rs` | `NonosExtraction.TypesIds` | `TypesIdsRefinement` |
| `tables_sl_pte` | `src/arch/x86_64/iommu/tables/sl_pte.rs` | `NonosExtraction.TablesSlPte` | `TablesSlPteRefinement` |
| `tables_context` | `src/arch/x86_64/iommu/tables/context.rs` | `NonosExtraction.TablesContext` | `TablesContextRefinement` |
| `boot_types_context` | `src/arch/x86_64/boot/types_context.rs` | `NonosExtraction.BootTypesContext` | `BootTypesContextRefinement` |
| `observability_policy` | `src/security/observability/policy.rs` | `ObservabilityPolicy` | `ObservabilityPolicyRefinement` |
| `key_management_types` | `src/security/crypto/key_management/types.rs` | `NonosExtraction.KeyManagementTypes` | `KeyManagementTypesRefinement` |
| `constant_time_select` | `src/crypto/util/constant_time/select.rs` | `NonosExtraction.ConstantTimeSelect` | `ConstantTimeSelectRefinement` |
| `multiboot_platform_types` | `src/arch/x86_64/multiboot/platform_types.rs` | `NonosExtraction.MultibootPlatformTypes` | `MultibootPlatformTypesRefinement` |
| `types_zone_stats` | `src/memory/phys/types/zone_stats.rs` | `TypesZoneStats` | `TypesZoneStatsRefinement` |
| `census_buf` | `src/hardware/broker/census/buf.rs` | `NonosExtraction.CensusBuf` | `CensusBufRefinement` |
| `types_bridge` | `src/drivers/pci/types/bridge.rs` | `NonosExtraction.TypesBridge` | `TypesBridgeRefinement` |
| `types_firmware` | `src/boot/handoff/types/firmware.rs` | `NonosExtraction.TypesFirmware` | `TypesFirmwareRefinement` |
| `tables_srat_memory` | `src/arch/x86_64/acpi/tables/srat_memory.rs` | `NonosExtraction.TablesSratMemory` | `TablesSratMemoryRefinement` |
| `pci_types` | `src/arch/x86_64/acpi/devices/pci/types.rs` | `NonosExtraction.PciTypes` | `PciTypesRefinement` |
| `aml_types` | `src/arch/x86_64/acpi/aml/types/mod.rs` | `NonosExtraction.AmlTypes` | `AmlTypesRefinement` |
| `translation_fault` | `src/arch/aarch64/mmu/translation/fault.rs` | `NonosExtraction.TranslationFault` | `TranslationFaultRefinement` |
| `types_permissions` | `src/memory/mmu/types/permissions.rs` | `NonosExtraction.TypesPermissions` | `TypesPermissionsRefinement` |
| `types_stack` | `src/memory/layout/types/stack.rs` | `NonosExtraction.TypesStack` | `TypesStackRefinement` |
| `nonos_inbox_stats` | `src/ipc/nonos_inbox/stats.rs` | `NonosInboxStats` | `NonosInboxStatsRefinement` |
| `tables_memory_desc` | `src/arch/x86_64/uefi/tables/memory_desc.rs` | `NonosExtraction.TablesMemoryDesc` | `TablesMemoryDescRefinement`, `TablesMemoryTypeRefinement` |
| `multiboot_modules_acpi` | `src/arch/x86_64/multiboot/modules_acpi.rs` | `NonosExtraction.MultibootModulesAcpi` | `MultibootModulesAcpiRefinement` |
| `cpu_msr_stats` | `src/arch/x86_64/cpu/msr_stats.rs` | `CpuMsrStats` | `CpuMsrStatsRefinement` |
| `tables_srat_other` | `src/arch/x86_64/acpi/tables/srat_other.rs` | `NonosExtraction.TablesSratOther` | `TablesSratOtherRefinement` |
| `contract_args` | `src/syscall/contract/args.rs` | `NonosExtraction.ContractArgs` | `ContractArgsRefinement` |
| `seqlock_pure` | `src/sys/sync/seqlock/pure.rs` | `NonosExtraction.SeqlockPure` | `SeqlockPureRefinement` |
| `civil_days` | `src/sys/clock/civil/days.rs` | `NonosExtraction.CivilDays` | `CivilDaysRefinement`, `TablesTimeRefinement` |
| `constant_time_aes` | `src/security/crypto/constant_time/aes.rs` | `ConstantTimeAes` | `ConstantTimeAesRefinement` |
| `verify_caps_bits` | `src/security/capsule_manifest/verify/caps_bits.rs` | `NonosExtraction.VerifyCapsBits` | `VerifyCapsBitsRefinement` |
| `context_cpu_context` | `src/process/context/cpu_context.rs` | `NonosExtraction.ContextCpuContext` | `ContextCpuContextRefinement` |
| `error_fault_info` | `src/memory/paging/error/fault_info.rs` | `NonosExtraction.ErrorFaultInfo` | `ErrorFaultInfoRefinement` |
| `types_percpu` | `src/memory/layout/types/percpu.rs` | `NonosExtraction.TypesPercpu` | `TypesPercpuRefinement` |
| `iommu_protection` | `src/memory/iommu/protection.rs` | `NonosExtraction.IommuProtection` | `IommuProtectionRefinement` |
| `timer_state` | `src/interrupts/timer/state.rs` | `TimerState` | `TimerStateRefinement` |
| `irq_reserved` | `src/hardware/broker/irq/reserved.rs` | `IrqReserved` | `IrqReservedRefinement` |
| `field_types` | `src/crypto/asymmetric/ed25519/field/types.rs` | `NonosExtraction.FieldTypes` | `FieldTypesRefinement` |
| `variable_firmware` | `src/arch/x86_64/uefi/variable/firmware.rs` | `NonosExtraction.VariableFirmware` | `VariableFirmwareRefinement` |
| `tables_time` | `src/arch/x86_64/uefi/tables/time.rs` | `NonosExtraction.TablesTime` | `TablesTimeRefinement` |
| `tables_memory_type` | `src/arch/x86_64/uefi/tables/memory_type.rs` | `NonosExtraction.TablesMemoryType` | `TablesMemoryTypeRefinement` |
| `uefi_secure_boot_status` | `src/arch/x86_64/uefi/secure_boot_status.rs` | `NonosExtraction.UefiSecureBootStatus` | `UefiSecureBootStatusRefinement` |
| `types_rate` | `src/arch/x86_64/time/rtc/types/rate.rs` | `NonosExtraction.TypesRate` | `TypesRateRefinement` |
| `cap_agaw` | `src/arch/x86_64/iommu/regs/cap/agaw.rs` | `NonosExtraction.CapAgaw` | `CapAgawRefinement` |
| `tables_srat_processor` | `src/arch/x86_64/acpi/tables/srat_processor.rs` | `NonosExtraction.TablesSratProcessor` | `TablesSratProcessorRefinement` |
| `hpet_registers` | `src/arch/x86_64/acpi/tables/hpet/registers.rs` | `NonosExtraction.HpetRegisters` | `HpetRegistersRefinement` |
| `fadt_profile` | `src/arch/x86_64/acpi/tables/fadt/profile.rs` | `NonosExtraction.FadtProfile` | `FadtProfileRefinement` |
| `data_interrupt` | `src/arch/x86_64/acpi/data/interrupt.rs` | `NonosExtraction.DataInterrupt` | `DataInterruptRefinement` |
| `mmu_mode` | `src/arch/riscv64/mmu/mode.rs` | `NonosExtraction.MmuMode` | `MmuModeRefinement` |
| `gic_state` | `src/arch/aarch64/gic/state.rs` | `GicState` | `GicStateRefinement` |
| `rtc_bcd` | `src/arch/x86_64/time/rtc/bcd.rs` | `NonosExtraction.RtcBcd` | `RtcBcdRefinement` |
| `surface_registry_ring_math` | `src/kernel_core/surface_registry/ring_math.rs` | `NonosExtraction.SurfaceRegistryRingMath` | `SurfaceRegistryRingMathRefinement` |
| `iommu_domain_id` | `src/memory/iommu/domain_id.rs` | `NonosExtraction.IommuDomainId` | `IommuDomainIdRefinement` |
| `iommu_device` | `src/memory/iommu/device.rs` | `NonosExtraction.IommuDevice` | `IommuDeviceRefinement` |
| `types_range` | `src/arch/x86_64/port/types/range.rs` | `NonosExtraction.TypesRange` | `TypesRangeRefinement` |
| `bti_pad` | `src/arch/aarch64/security/bti/pad.rs` | `NonosExtraction.BtiPad` | `BtiPadRefinement` |
| `keyring_capsule_types` | `src/security/keyring_capsule/types.rs` | `NonosExtraction.KeyringCapsuleTypes` | `KeyringCapsuleTypesRefinement` |
| `types_protection` | `src/memory/mmu/types/protection.rs` | `NonosExtraction.TypesProtection` | `TypesProtectionRefinement` |
| `types_stats_snapshot` | `src/memory/mmio/types/stats_snapshot.rs` | `NonosExtraction.TypesStatsSnapshot` | `TypesStatsSnapshotRefinement` |
| `pio_types` | `src/hardware/broker/pio/types.rs` | `NonosExtraction.PioTypes` | `PioTypesRefinement` |
| `types_device_id` | `src/drivers/pci/types/device_id.rs` | `NonosExtraction.TypesDeviceId` | `TypesDeviceIdRefinement` |
| `alg_id_types` | `src/crypto/asymmetric/alg_id/types.rs` | `NonosExtraction.AlgIdTypes` | `AlgIdTypesRefinement` |
| `main_mode` | `src/boot/main/mode.rs` | `NonosExtraction.MainMode` | `MainModeRefinement` |
| `port_stats_snapshot` | `src/arch/x86_64/port/stats_snapshot.rs` | `NonosExtraction.PortStatsSnapshot` | `PortStatsSnapshotRefinement` |
| `offsets_invalidate` | `src/arch/x86_64/iommu/regs/offsets/invalidate.rs` | `NonosExtraction.OffsetsInvalidate` | `OffsetsInvalidateRefinement` |
| `offsets_fault` | `src/arch/x86_64/iommu/regs/offsets/fault.rs` | `NonosExtraction.OffsetsFault` | `OffsetsFaultRefinement` |
| `cap_limits` | `src/arch/x86_64/iommu/regs/cap/limits.rs` | `NonosExtraction.CapLimits` | `CapLimitsRefinement` |
| `cap_fault` | `src/arch/x86_64/iommu/regs/cap/fault.rs` | `NonosExtraction.CapFault` | `CapFaultRefinement` |
| `cap_behaviour` | `src/arch/x86_64/iommu/regs/cap/behaviour.rs` | `NonosExtraction.CapBehaviour` | `CapBehaviourRefinement` |
| `apic_timer_mode` | `src/arch/x86_64/interrupt/apic/timer_mode.rs` | `NonosExtraction.ApicTimerMode` | `ApicTimerModeRefinement` |
| `context_rflags` | `src/arch/x86_64/context/rflags.rs` | `NonosExtraction.ContextRflags` | `ContextRflagsRefinement` |
| `i2c_types` | `src/arch/x86_64/acpi/devices/i2c/types.rs` | `NonosExtraction.I2cTypes` | `I2cTypesRefinement` |
| `data_numa` | `src/arch/x86_64/acpi/data/numa.rs` | `NonosExtraction.DataNuma` | `DataNumaRefinement` |
| `registers_plic` | `src/arch/riscv64/plic/registers/plic.rs` | `NonosExtraction.RegistersPlic` | `RegistersPlicRefinement` |
| `attributes_kind` | `src/arch/aarch64/mmu/attributes/kind.rs` | `NonosExtraction.AttributesKind` | `AttributesKindRefinement` |
| `memory_consts` | `src/syscall/microkernel/memory/consts.rs` | `NonosExtraction.MemoryConsts` | `MemoryConstsRefinement` |
| `dispatch_args` | `src/syscall/microkernel/dispatch/args.rs` | `NonosExtraction.DispatchArgs` | `DispatchArgsRefinement` |
| `trampoline_per_ap` | `src/smp/trampoline/per_ap.rs` | `NonosExtraction.TrampolinePerAp` | `TrampolinePerApRefinement` |
| `types_pte` | `src/memory/mmu/types/pte.rs` | `NonosExtraction.TypesPte` | `TypesPteRefinement` |
| `mmio_constants` | `src/memory/mmio/constants.rs` | `NonosExtraction.MmioConstants` | `MmioAlignUpRefinement`, `MmioConstantsRefinement` |
| `constants_address_packing` | `src/drivers/pci/constants/address_packing.rs` | `NonosExtraction.ConstantsAddressPacking` | `ConstantsAddressPackingRefinement` |
| `random_api_entropy_check` | `src/crypto/random_api/entropy_check.rs` | `NonosExtraction.RandomApiEntropyCheck` | `RandomApiEntropyCheckRefinement` |
| `diag_cpl` | `src/arch/x86_64/diag/cpl.rs` | `NonosExtraction.DiagCpl` | `DiagCplRefinement` |
| `cpu_cache_assoc` | `src/arch/x86_64/cpu/cache_assoc.rs` | `NonosExtraction.CpuCacheAssoc` | `CpuCacheAssocRefinement` |
| `validation_simd_level` | `src/arch/x86_64/boot/validation/simd_level.rs` | `NonosExtraction.ValidationSimdLevel` | `ValidationSimdLevelRefinement` |
| `sdt_entry_count` | `src/arch/x86_64/acpi/tables/sdt/entry_count.rs` | `NonosExtraction.SdtEntryCount` | `SdtEntryCountRefinement` |
| `hpet_protection` | `src/arch/x86_64/acpi/tables/hpet/protection.rs` | `NonosExtraction.HpetProtection` | `HpetProtectionRefinement` |
| `data_stats` | `src/arch/x86_64/acpi/data/stats.rs` | `NonosExtraction.DataStats` | `DataStatsRefinement` |
| `data_processor` | `src/arch/x86_64/acpi/data/processor.rs` | `NonosExtraction.DataProcessor` | `DataProcessorRefinement` |
| `data_ioapic` | `src/arch/x86_64/acpi/data/ioapic.rs` | `NonosExtraction.DataIoapic` | `DataIoapicRefinement` |
| `walker_align` | `src/arch/fdt/walker/align.rs` | `NonosExtraction.WalkerAlign` | `WalkerAlignRefinement` |
| `pci_info` | `src/arch/fdt/find/pci/info.rs` | `NonosExtraction.PciInfo` | `PciInfoRefinement` |
| `mte_mode` | `src/arch/aarch64/security/mte/mode.rs` | `NonosExtraction.MteMode` | `MteModeRefinement` |
| `bti_guard` | `src/arch/aarch64/security/bti/guard.rs` | `NonosExtraction.BtiGuard` | `BtiGuardRefinement`, `BtiPadRefinement` |
| `redistributor_device` | `src/arch/aarch64/gic/redistributor/device.rs` | `NonosExtraction.RedistributorDevice` | `RedistributorDeviceRefinement` |
| `distributor_device` | `src/arch/aarch64/gic/distributor/device.rs` | `NonosExtraction.DistributorDevice` | `DistributorDeviceRefinement` |
| `heap_types_stats` | `src/memory/heap/types/stats.rs` | `NonosExtraction.HeapTypesStats` | `HeapTypesStatsRefinement` |
| `buddy_types_stats` | `src/memory/buddy_alloc/types/stats.rs` | `NonosExtraction.BuddyTypesStats` | `BuddyTypesStatsRefinement` |
| `riscv64_context_types` | `src/arch/riscv64/context/types.rs` | `NonosExtraction.Riscv64ContextTypes` | `Riscv64ContextTypesRefinement` |
| `aarch64_context_types` | `src/arch/aarch64/context/types.rs` | `NonosExtraction.Aarch64ContextTypes` | `Aarch64ContextTypesRefinement` |
| `riscv64_fpu_context` | `src/arch/riscv64/fpu/context.rs` | `NonosExtraction.Riscv64FpuContext` | `Riscv64FpuContextRefinement` |
| `aarch64_fpu_context` | `src/arch/aarch64/fpu/context.rs` | `NonosExtraction.Aarch64FpuContext` | `Aarch64FpuContextRefinement` |
| `encode_attrs` | `src/arch/aarch64/gic/its/encode/attrs.rs` | `NonosExtraction.EncodeAttrs` | `EncodeAttrsRefinement` |
| `encode_lpi` | `src/arch/aarch64/gic/its/encode/lpi.rs` | `NonosExtraction.EncodeLpi` | `EncodeLpiRefinement` |
| `idle_states_format` | `src/arch/aarch64/idle_states/format.rs` | `NonosExtraction.IdleStatesFormat` | `IdleStatesFormatRefinement` |
| `encode_cmd` | `src/arch/aarch64/iommu/smmu/encode/cmd.rs` | `NonosExtraction.EncodeCmd` | `EncodeCmdRefinement` |
| `encode_oas` | `src/arch/aarch64/iommu/smmu/encode/oas.rs` | `NonosExtraction.EncodeOas` | `EncodeOasRefinement` |
| `encode_pte` | `src/arch/aarch64/iommu/smmu/encode/pte.rs` | `NonosExtraction.EncodePte` | `EncodePteRefinement` |
| `encode_queue` | `src/arch/aarch64/iommu/smmu/encode/queue.rs` | `NonosExtraction.EncodeQueue` | `EncodeQueueRefinement` |
| `encode_ste` | `src/arch/aarch64/iommu/smmu/encode/ste.rs` | `NonosExtraction.EncodeSte` | `EncodeSteRefinement` |
| `mmu_tlbi_operand` | `src/arch/aarch64/mmu/tlbi_operand.rs` | `NonosExtraction.MmuTlbiOperand` | `MmuTlbiOperandRefinement` |
| `trampoline_geometry` | `src/arch/aarch64/mmu/trampoline/geometry.rs` | `NonosExtraction.TrampolineGeometry` | `TrampolineGeometryRefinement` |
| `bti_built` | `src/arch/aarch64/security/bti/built.rs` | `NonosExtraction.BtiBuilt` | `BtiBuiltRefinement` |
| `epd1_step` | `src/arch/aarch64/security/epd1/step.rs` | `NonosExtraction.Epd1Step` | `Epd1StepRefinement` |
| `spectre_cores` | `src/arch/aarch64/security/spectre/cores.rs` | `NonosExtraction.SpectreCores` | `SpectreCoresRefinement` |
| `broadcast_halves` | `src/arch/aarch64/timer/broadcast/halves.rs` | `NonosExtraction.BroadcastHalves` | `BroadcastHalvesRefinement` |
| `common_low32_sizing` | `src/arch/common/low32_sizing.rs` | `NonosExtraction.CommonLow32Sizing` | `CommonLow32SizingRefinement` |
| `hw_madt_cpu` | `src/arch/x86_64/acpi/hw/madt_cpu.rs` | `NonosExtraction.HwMadtCpu` | `HwMadtCpuRefinement` |
| `hv_regs` | `src/arch/x86_64/hypervisor/hv/regs.rs` | `NonosExtraction.HvRegs` | `HvRegsRefinement` |
| `apic_plan` | `src/arch/x86_64/interrupt/apic/plan.rs` | `NonosExtraction.ApicPlan` | `ApicBasePhysRefinement`, `ApicPlanRefinement` |
| `acs_rule` | `src/arch/x86_64/iommu/acs/rule.rs` | `NonosExtraction.AcsRule` | `AcsRuleRefinement` |
| `amd_vi_intr_rule` | `src/arch/x86_64/iommu/amd_vi/intr_rule.rs` | `NonosExtraction.AmdViIntrRule` | `AmdViIntrRuleRefinement`, `AmdViRemapRefinement` |
| `amd_vi_pte` | `src/arch/x86_64/iommu/amd_vi/pte.rs` | `NonosExtraction.AmdViPte` | `AmdViPteRefinement`, `AmdViRingIndexRefinement` |
| `amd_vi_regs` | `src/arch/x86_64/iommu/amd_vi/regs.rs` | `NonosExtraction.AmdViRegs` | `AmdViRegsRefinement`, `AmdViRingBaseRefinement`, `AmdViRingIndexRefinement` |
| `globals_identity_devices` | `src/arch/x86_64/iommu/globals/identity_devices.rs` | `NonosExtraction.GlobalsIdentityDevices` | `GlobalsIdentityDevicesRefinement` |
| `iommu_handover` | `src/arch/x86_64/iommu/handover.rs` | `NonosExtraction.IommuHandover` | `IommuHandoverRefinement` |
| `mapping_flush_rule` | `src/arch/x86_64/iommu/mapping/flush_rule.rs` | `NonosExtraction.MappingFlushRule` | `MappingFlushRuleRefinement` |
| `cap_drain` | `src/arch/x86_64/iommu/regs/cap/drain.rs` | `NonosExtraction.CapDrain` | `CapDrainRefinement` |
| `cap_extended` | `src/arch/x86_64/iommu/regs/cap/extended.rs` | `NonosExtraction.CapExtended` | `CapExtendedBitsRefinement`, `CapExtendedRefinement` |
| `offsets_global` | `src/arch/x86_64/iommu/regs/offsets/global.rs` | `NonosExtraction.OffsetsGlobal` | `OffsetsGlobalRefinement` |
| `offsets_queue` | `src/arch/x86_64/iommu/regs/offsets/queue.rs` | `NonosExtraction.OffsetsQueue` | `InvQueueRefinement`, `OffsetsQueueRefinement` |
| `offsets_remap` | `src/arch/x86_64/iommu/regs/offsets/remap.rs` | `NonosExtraction.OffsetsRemap` | `OffsetsRemapRefinement`, `RemapIrtaRefinement`, `RemapStrictRefinement` |
| `multiboot_stats` | `src/arch/x86_64/multiboot/stats.rs` | `MultibootStats` | `MultibootStatsRefinement` |
| `pat_value` | `src/arch/x86_64/pat/value.rs` | `NonosExtraction.PatValue` | `PatValueRefinement`, `PatWcRefinement` |
| `smm_stats` | `src/arch/x86_64/smm/stats.rs` | `SmmStats` | `SmmStatsRefinement` |
| `calibration_math` | `src/arch/x86_64/time/tsc/calibration/math.rs` | `NonosExtraction.CalibrationMath` | `CalibrationMathRefinement` |
| `assign_boot_command` | `src/bus/pci/assign/boot_command.rs` | `NonosExtraction.AssignBootCommand` | `AssignBootCommandRefinement`, `PciBootCommandRefinement` |
| `assign_command_rule` | `src/bus/pci/assign/command_rule.rs` | `NonosExtraction.AssignCommandRule` | `AssignCommandRuleRefinement` |
| `entropy_credit` | `src/crypto/util/rng/entropy/credit.rs` | `NonosExtraction.EntropyCredit` | `EntropyCreditRefinement`, `EntropySeedRuleRefinement` |
| `entropy_health` | `src/crypto/util/rng/entropy/health.rs` | `NonosExtraction.EntropyHealth` | `EntropyHealthRefinement` |
| `domain_ids` | `src/drivers/pci/vmd/domain/ids.rs` | `NonosExtraction.DomainIds` | `DomainIdsRefinement`, `VmdIdsRefinement` |
| `cryptoblock_pending_rule` | `src/fs/cryptoblock/pending_rule.rs` | `NonosExtraction.CryptoblockPendingRule` | `CryptoblockPendingRuleRefinement`, `PendingRunSendRefinement` |
| `procfs_loadavg_math` | `src/process/scheduler/loadavg/math.rs` | `NonosExtraction.ProcfsLoadavgMath` | `ProcfsLoadavgMathRefinement` |
| `gpt_array` | `src/hardware/block_device/gpt/array.rs` | `GptArray` | `GptArrayRefinement` |
| `store_copy_span` | `src/hardware/block_device/store_copy/span.rs` | `StoreCopySpan` | `StoreCopySpanRefinement` |
| `block_device_volume_rule` | `src/hardware/block_device/volume_rule.rs` | `NonosExtraction.BlockDeviceVolumeRule` | `BlockDeviceVolumeRuleRefinement` |
| `wire_slow_rule` | `src/hardware/block_device/wire/slow_rule.rs` | `NonosExtraction.WireSlowRule` | `WireSlowRuleRefinement` |
| `acpi_critical_watch` | `src/hardware/broker/acpi/critical_watch.rs` | `AcpiCriticalWatch` | `AcpiCriticalWatchRefinement` |
| `acpi_sleep_request` | `src/hardware/broker/acpi/sleep_request.rs` | `NonosExtraction.AcpiSleepRequest` | `AcpiSleepRequestRefinement` |
| `bootfb_cover_rule` | `src/hardware/broker/bootfb/cover_rule.rs` | `NonosExtraction.BootfbCoverRule` | `BootfbCoverRuleRefinement` |
| `claim_reset_rule` | `src/hardware/broker/claim/reset_rule.rs` | `NonosExtraction.ClaimResetRule` | `ClaimResetRuleRefinement` |
| `claim_types` | `src/hardware/broker/claim/types.rs` | `NonosExtraction.ClaimTypes` | `ClaimTypesRefinement` |
| `wipe_bits_rule` | `src/hardware/broker/claim/wipe/bits_rule.rs` | `NonosExtraction.WipeBitsRule` | `WipeBitsRuleRefinement` |
| `confine_acs_rule` | `src/hardware/broker/confine/acs_rule.rs` | `NonosExtraction.ConfineAcsRule` | `ConfineAcsRuleRefinement` |
| `confine_decide` | `src/hardware/broker/confine/decide.rs` | `NonosExtraction.ConfineDecide` | `ConfineDecideRefinement` |
| `confine_group_rule` | `src/hardware/broker/confine/group_rule.rs` | `NonosExtraction.ConfineGroupRule` | `ConfineGroupRuleRefinement` |
| `confine_iova_space` | `src/hardware/broker/confine/iova_space.rs` | `NonosExtraction.ConfineIovaSpace` | `ConfineIovaSpaceRefinement` |
| `confine_virtio_rule` | `src/hardware/broker/confine/virtio_rule.rs` | `ConfineVirtioRule` | `ConfineVirtioRuleRefinement` |
| `dma_acpi_stop` | `src/hardware/broker/dma/acpi_stop.rs` | `NonosExtraction.DmaAcpiStop` | `DmaAcpiStopRefinement` |
| `dma_kept_rule` | `src/hardware/broker/dma/kept_rule.rs` | `NonosExtraction.DmaKeptRule` | `DmaKeptRuleRefinement` |
| `dma_placement` | `src/hardware/broker/dma/placement.rs` | `NonosExtraction.DmaPlacement` | `DmaPlacementRefinement` |
| `pool_sizing` | `src/hardware/broker/dma/pool/sizing.rs` | `PoolSizing` | `PoolSizingRefinement` |
| `broker_firmware_flash` | `src/hardware/broker/firmware_flash.rs` | `BrokerFirmwareFlash` | `BrokerFirmwareFlashRefinement` |
| `holder_rule` | `src/hardware/broker/holder/rule.rs` | `NonosExtraction.HolderRule` | `HolderRuleRefinement` |
| `bind_msi_layout` | `src/hardware/broker/irq/bind/msi_layout.rs` | `NonosExtraction.BindMsiLayout` | `BindMsiLayoutRefinement`, `MsiOpenFirstRefinement` |
| `mmio_cache` | `src/hardware/broker/mmio/cache.rs` | `NonosExtraction.MmioCache` | `MmioCacheRefinement` |
| `mmio_forbidden` | `src/hardware/broker/mmio/forbidden.rs` | `NonosExtraction.MmioForbidden` | `MmioForbiddenRefinement` |
| `pci_command_rule` | `src/hardware/broker/pci/command_rule.rs` | `NonosExtraction.PciCommandRule` | `PciCommandRuleRefinement` |
| `access_reset_rule` | `src/hardware/broker/pio/access/reset_rule.rs` | `NonosExtraction.AccessResetRule` | `AccessResetRuleRefinement`, `PioResetRuleRefinement` |
| `pio_fixed_line` | `src/hardware/broker/pio/fixed_line.rs` | `NonosExtraction.PioFixedLine` | `PioFixedLineRefinement`, `PioOwnsLineRefinement` |
| `broker_shown` | `src/hardware/broker/shown.rs` | `NonosExtraction.BrokerShown` | `BrokerShownRefinement` |
| `broker_windows` | `src/hardware/broker/windows.rs` | `NonosExtraction.BrokerWindows` | `BrokerWindowsRefinement` |
| `inventory_platform_sd` | `src/hardware/inventory/platform_sd.rs` | `NonosExtraction.InventoryPlatformSd` | `InventoryPlatformSdRefinement`, `PlatformSdHostRefinement` |
| `inventory_spi_host` | `src/hardware/inventory/spi_host.rs` | `NonosExtraction.InventorySpiHost` | `InventorySpiHostRefinement` |
| `client_lba_map` | `src/hardware/nvme_capsule/client/lba_map.rs` | `ClientLbaMap` | `ClientLbaMapRefinement`, `LbaMapLimitRefinement` |
| `framebuffer_hidpi` | `src/kernel_core/init/framebuffer/hidpi.rs` | `NonosExtraction.FramebufferHidpi` | `FramebufferHidpiRefinement` |
| `runner_secret_log` | `src/kernel_core/process_spawn/capsule_spawn/runner/secret_log.rs` | `NonosExtraction.RunnerSecretLog` | `RunnerSecretLogRefinement` |
| `pin_register_race` | `src/kernel_core/surface_registry/pin/register_race.rs` | `NonosExtraction.PinRegisterRace` | `PinRegisterRaceRefinement`, `SurfaceRangesMeetRefinement` |
| `share_rule` | `src/kernel_core/surface_registry/share/rule.rs` | `NonosExtraction.ShareRule` | `ShareRuleRefinement` |
| `backend_serial_budget` | `src/log/backend/serial_budget.rs` | `NonosExtraction.BackendSerialBudget` | `BackendSerialBudgetRefinement` |
| `encryption_types` | `src/memory/encryption/types.rs` | `EncryptionTypes` | `EncryptionTypesRefinement` |
| `manager_sizing` | `src/memory/heap/manager/sizing.rs` | `NonosExtraction.ManagerSizing` | `HeapSecondRegionRefinement`, `ManagerSizingRefinement` |
| `iommu_backend_unsupported_fault` | `src/memory/iommu/backend_unsupported_fault.rs` | `NonosExtraction.IommuBackendUnsupportedF` | `IommuBackendUnsupportedFRefinement` |
| `directory_slot` | `src/memory/paging/manager/directory/slot.rs` | `DirectorySlot` | `DirectorySlotRefinement` |
| `stats_state` | `src/memory/paging/stats/state.rs` | `StatsState` | `StatsStateRefinement` |
| `table_thread_start` | `src/process/core/table/thread_start.rs` | `NonosExtraction.TableThreadStart` | `TableThreadStartRefinement` |
| `exit_kept_table` | `src/process/exit/kept_table.rs` | `NonosExtraction.ExitKeptTable` | `ExitKeptTableRefinement` |
| `peer_lock_stripe` | `src/process/foreign/peer_lock/stripe.rs` | `NonosExtraction.PeerLockStripe` | `PeerLockStripeRefinement` |
| `foreign_room` | `src/process/foreign/room.rs` | `NonosExtraction.ForeignRoom` | `ForeignRoomRefinement` |
| `memory_encryption_types` | `src/security/hardening/memory_encryption/types.rs` | `NonosExtraction.MemoryEncryptionTypes` | `MemoryEncryptionTypesRefinement` |
| `image_ceiling_rule` | `src/security/image_ceiling/rule.rs` | `NonosExtraction.ImageCeilingRule` | `ImageCeilingRuleRefinement` |
| `zerostate_keep_rule` | `src/security/zerostate/keep_rule.rs` | `NonosExtraction.ZerostateKeepRule` | `ZerostateKeepRuleRefinement` |
| `zerostate_volume_rule` | `src/security/zerostate/volume_rule.rs` | `NonosExtraction.ZerostateVolumeRule` | `ZerostateVolumeRuleRefinement` |
| `lifecycle_transport_rule` | `src/services/lifecycle/transport_rule.rs` | `NonosExtraction.LifecycleTransportRule` | `LifecycleTransportRuleRefinement`, `TransportTakeOverRefinement` |
| `smp_boot_budget` | `src/smp/boot_budget.rs` | `SmpBootBudget` | `SmpBootBudgetRefinement` |
| `smp_boot_claim` | `src/smp/boot_claim.rs` | `SmpBootClaim` | `SmpBootClaimRefinement` |
| `smp_spin_watch` | `src/smp/spin_watch.rs` | `NonosExtraction.SmpSpinWatch` | `SmpSpinWatchRefinement` |
| `core_scale` | `src/sys/clock/core/scale.rs` | `CoreScale` | `CoreScaleRefinement` |
| `acpi_owner_gate` | `src/syscall/microkernel/acpi/owner_gate.rs` | `AcpiOwnerGate` | `AcpiOwnerGateRefinement` |
| `capability_grant_rule` | `src/syscall/microkernel/capability/grant_rule.rs` | `NonosExtraction.CapabilityGrantRule` | `CapabilityGrantRuleRefinement` |
| `call_silence` | `src/syscall/microkernel/ipc/call/silence.rs` | `NonosExtraction.CallSilence` | `CallSilenceRefinement` |
| `call_verdict` | `src/syscall/microkernel/ipc/call/verdict.rs` | `NonosExtraction.CallVerdict` | `CallVerdictRefinement` |
| `ipc_enqueued_at` | `src/syscall/microkernel/ipc/enqueued_at.rs` | `NonosExtraction.IpcEnqueuedAt` | `IpcEnqueuedAtRefinement`, `IpcEnqueuedUptimeRefinement` |
| `pending_reply_share` | `src/syscall/microkernel/ipc/pending_reply/share.rs` | `NonosExtraction.PendingReplyShare` | `PendingReplyShareRefinement` |
| `ipc_recv_meta` | `src/syscall/microkernel/ipc/recv_meta.rs` | `NonosExtraction.IpcRecvMeta` | `IpcRecvMetaRefinement` |
| `irq_bound` | `src/syscall/microkernel/irq/bound.rs` | `NonosExtraction.IrqBound` | `IrqBoundRefinement` |
| `prove_job_rate` | `src/userspace/init/prove_job/rate.rs` | `NonosExtraction.ProveJobRate` | `ProveJobRateRefinement` |
| `cap_table` | `src/syscall/contract/cap_table` | `CapTable` | `CapTableRefinement`, `CapTableRefinementLemmas` |
| `allowlist` | `src/syscall` | `Allowlist` | `AllowlistLibRefinement`, `AllowlistRefinement` |
| `workbench_rule` | `src/security/workbench/rule` | `NonosExtraction.WorkbenchRule` | `WorkbenchRuleRefinement` |
| `agent_rules` | `userland/agent_graph/src/rules/` | `NonosExtraction.AgentRules` | `AgentRulesRefinement` |
| `allowance_rule` | `userland/nonos_allowance/src/rule.rs` | `NonosExtraction.AllowanceRule` | `AllowanceRuleRefinement` |
| `box_rules` | `userland/capsule_linux/src/linux/boxed/folders.rs` | `NonosExtraction.BoxRules` | `BoxRulesRefinement` |
