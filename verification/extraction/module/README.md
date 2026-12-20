# `module`: generated extraction crates

Generated: do not edit. `tools/extraction/module_crate.py` writes every crate here: one crate per kernel file, extracting every function of the file and the modules it refers to, started at the module itself. Each includes the kernel source by `#[path]`, so Charon reads the MIR rustc compiles for the kernel, and Aeneas writes the Lean beside the proofs in `verification/extraction/lean`.

| | |
|---|---|
| Crates | 493, listed in `verification/extraction/modules.json` |
| With a refinement theorem | 135 |
| Add a crate | `python3 tools/extraction/module_crate.py src/PATH/FILE.rs` |
| Drift check | `python3 tools/extraction/module_crate.py --check` |
| This page | `python3 tools/extraction/family_readme.py` |

The drift check rebuilds each crate and fails when its Lean differs from the committed Lean: a kernel change that alters extracted code is looked at before the proofs are trusted again. A crate with no theorem below is held to that check alone.

## Proved

| Crate | Kernel source | Lean | Proved in |
|---|---|---|---|
| `arch_cache_span` | `src/arch/cache_span.rs` | `NonosExtraction.ModArchCacheSpan` | `CacheSpanLinesRefinement` |
| `arch_x86_64_acpi_aml_scan` | `src/arch/x86_64/acpi/aml/scan.rs` | `NonosExtraction.ModArchX8664AcpiAmlScan` | `AmlHexDigitRefinement` |
| `arch_x86_64_acpi_data_pcie` | `src/arch/x86_64/acpi/data/pcie.rs` | `NonosExtraction.ModArchX8664AcpiDataPcie` | `PcieConfigAddressRefinement` |
| `arch_x86_64_acpi_hw_gas` | `src/arch/x86_64/acpi/hw/gas.rs` | `NonosExtraction.ModArchX8664AcpiHwGas` | `GasAccessBitsRefinement` |
| `arch_x86_64_acpi_hw_power_button` | `src/arch/x86_64/acpi/hw/power_button.rs` | `NonosExtraction.ModArchX8664AcpiHwPowerButton` | `Pm1PortRefinement` |
| `arch_x86_64_acpi_hw_power_button_arm` | `src/arch/x86_64/acpi/hw/power_button_arm.rs` | `NonosExtraction.ModArchX8664AcpiHwPowerButtonArm` | `Pm1PortRefinement` |
| `arch_x86_64_acpi_parser_other_srat_decode` | `src/arch/x86_64/acpi/parser/other/srat_decode.rs` | `NonosExtraction.ModArchX8664AcpiParserOtherSratDecode` | `SratWordsRefinement` |
| `arch_x86_64_acpi_parser_other_unit_base` | `src/arch/x86_64/acpi/parser/other/unit_base.rs` | `NonosExtraction.ModArchX8664AcpiParserOtherUnitBase` | `UnitBaseCheckRefinement` |
| `arch_x86_64_acpi_tables_rsdp_extended` | `src/arch/x86_64/acpi/tables/rsdp_extended.rs` | `NonosExtraction.ModArchX8664AcpiTablesRsdpExtended` | `RsdpChecksumLoopsRefinement` |
| `arch_x86_64_cpu_hybrid` | `src/arch/x86_64/cpu/hybrid.rs` | `NonosExtraction.ModArchX8664CpuHybrid` | `CpuHybridRefinement` |
| `arch_x86_64_hypervisor_backdoor_rule` | `src/arch/x86_64/hypervisor/backdoor_rule.rs` | `NonosExtraction.ModArchX8664HypervisorBackdoorRule` | `BackdoorCallRefinement` |
| `arch_x86_64_hypervisor_hv_ring` | `src/arch/x86_64/hypervisor/hv/ring.rs` | `NonosExtraction.ModArchX8664HypervisorHvRing` | `SynicRingRefinement` |
| `arch_x86_64_hypervisor_state` | `src/arch/x86_64/hypervisor/state.rs` | `NonosExtraction.ModArchX8664HypervisorState` | `HypervisorCodeRefinement` |
| `arch_x86_64_interrupt_broker_vectors` | `src/arch/x86_64/interrupt/broker/vectors.rs` | `NonosExtraction.ModArchX8664InterruptBrokerVectors` | `BrokerVectorRefinement` |
| `arch_x86_64_interrupt_ioapic_ops_route_line_mode` | `src/arch/x86_64/interrupt/ioapic/ops_route/line_mode.rs` | `NonosExtraction.ModArchX8664InterruptIoapicOpsRouteLineMode` | `IoapicLineModeRefinement` |
| `arch_x86_64_iommu_amd_vi_efr` | `src/arch/x86_64/iommu/amd_vi/efr.rs` | `NonosExtraction.ModArchX8664IommuAmdViEfr` | `AmdViHatsRefinement` |
| `arch_x86_64_iommu_mapping_validate_range` | `src/arch/x86_64/iommu/mapping/validate_range.rs` | `NonosExtraction.ModArchX8664IommuMappingValidateRange` | `IommuValidateRangeRefinement` |
| `arch_x86_64_iommu_regs_cap_shared` | `src/arch/x86_64/iommu/regs/cap/shared.rs` | `NonosExtraction.ModArchX8664IommuRegsCapShared` | `IommuAllSupportRefinement`, `IommuSharedLevelsRefinement` |
| `arch_x86_64_iommu_remap_ioapic_rte` | `src/arch/x86_64/iommu/remap/ioapic_rte.rs` | `NonosExtraction.ModArchX8664IommuRemapIoapicRte` | `IoapicRteIndexRefinement` |
| `arch_x86_64_iommu_remap_irte` | `src/arch/x86_64/iommu/remap/irte.rs` | `NonosExtraction.ModArchX8664IommuRemapIrte` | `IrteRoundTripRefinement` |
| `arch_x86_64_iommu_unit_queue_descriptor` | `src/arch/x86_64/iommu/unit/queue/descriptor.rs` | `NonosExtraction.ModArchX8664IommuUnitQueueDescriptor` | `IotlbDescriptorRefinement` |
| `boot_handoff_types_map_window` | `src/boot/handoff/types/map_window.rs` | `NonosExtraction.ModBootHandoffTypesMapWindow` | `HandoffMapWindowRefinement` |
| `boot_panic_stage` | `src/boot/panic/stage.rs` | `NonosExtraction.ModBootPanicStage` | `PanicStageRefinement` |
| `capabilities_bits` | `src/capabilities/bits.rs` | `NonosExtraction.ModCapabilitiesBits` | `CapsResolveRefinement` |
| `capabilities_core_quota` | `src/capabilities/core/quota.rs` | `NonosExtraction.ModCapabilitiesCoreQuota` | `CapCoreQuotaRefinement` |
| `capabilities_core_step` | `src/capabilities/core/step.rs` | `NonosExtraction.ModCapabilitiesCoreStep` | `CapCoreViewRefinement`, `ObjectsNamedRefinement`, `RetainKeepsRefinement`, `StepQuotaRefinement` |
| `crypto_asymmetric_alg_id_types` | `src/crypto/asymmetric/alg_id/types.rs` | `NonosExtraction.ModCryptoAsymmetricAlgIdTypes` | `AlgIdCodeRefinement` |
| `crypto_asymmetric_ed25519_field_add` | `src/crypto/asymmetric/ed25519/field/add.rs` | `NonosExtraction.ModCryptoAsymmetricEd25519FieldAdd` | `FieldAddRefinement` |
| `crypto_asymmetric_ed25519_field_arithmetic` | `src/crypto/asymmetric/ed25519/field/arithmetic.rs` | `NonosExtraction.ModCryptoAsymmetricEd25519FieldArithmetic` | `FieldMulRefinement` |
| `crypto_asymmetric_ed25519_field_compare` | `src/crypto/asymmetric/ed25519/field/compare.rs` | `NonosExtraction.ModCryptoAsymmetricEd25519FieldCompare` | `FieldEqualRefinement` |
| `crypto_asymmetric_ed25519_field_power` | `src/crypto/asymmetric/ed25519/field/power.rs` | `NonosExtraction.ModCryptoAsymmetricEd25519FieldPower` | `FieldPowerRefinement` |
| `crypto_asymmetric_ed25519_field_serialize` | `src/crypto/asymmetric/ed25519/field/serialize.rs` | `NonosExtraction.ModCryptoAsymmetricEd25519FieldSerialize` | `FieldSerializeRefinement` |
| `crypto_asymmetric_ed25519_field_tobytes` | `src/crypto/asymmetric/ed25519/field/tobytes.rs` | `NonosExtraction.ModCryptoAsymmetricEd25519FieldTobytes` | `FieldTobytesRefinement` |
| `crypto_asymmetric_ed25519_point_canon` | `src/crypto/asymmetric/ed25519/point/canon.rs` | `NonosExtraction.ModCryptoAsymmetricEd25519PointCanon` | `PointCanonRefinement` |
| `crypto_asymmetric_ed25519_point_ops` | `src/crypto/asymmetric/ed25519/point/ops.rs` | `NonosExtraction.ModCryptoAsymmetricEd25519PointOps` | `PointAddRefinement` |
| `crypto_asymmetric_ed25519_point_pack` | `src/crypto/asymmetric/ed25519/point/pack.rs` | `NonosExtraction.ModCryptoAsymmetricEd25519PointPack` | `PointUnpackRefinement` |
| `crypto_asymmetric_ed25519_point_scalarmult` | `src/crypto/asymmetric/ed25519/point/scalarmult.rs` | `NonosExtraction.ModCryptoAsymmetricEd25519PointScalarmult` | `PointLadderRefinement` |
| `crypto_asymmetric_ed25519_scalar_constants` | `src/crypto/asymmetric/ed25519/scalar/constants.rs` | `NonosExtraction.ModCryptoAsymmetricEd25519ScalarConstants` | `ScalarLRefinement` |
| `crypto_asymmetric_ed25519_scalar_ops` | `src/crypto/asymmetric/ed25519/scalar/ops.rs` | `NonosExtraction.ModCryptoAsymmetricEd25519ScalarOps` | `ScGeBitsRefinement` |
| `crypto_util_argon2_params` | `src/crypto/util/argon2/params.rs` | `NonosExtraction.ModCryptoUtilArgon2Params` | `Argon2BlocksRefinement` |
| `crypto_util_constant_time_compare` | `src/crypto/util/constant_time/compare.rs` | `NonosExtraction.ModCryptoUtilConstantTimeCompare` | `PointDecodeRefinement` |
| `crypto_util_rng_entropy_health` | `src/crypto/util/rng/entropy/health.rs` | `NonosExtraction.ModCryptoUtilRngEntropyHealth` | `EntropyHealthTestsRefinement` |
| `drivers_pci_bar_slots` | `src/drivers/pci/bar/slots.rs` | `NonosExtraction.ModDriversPciBarSlots` | `PciBarSlotsRefinement` |
| `drivers_pci_config_check` | `src/drivers/pci/config/check.rs` | `NonosExtraction.ModDriversPciConfigCheck` | `PciConfigCheckRefinement` |
| `drivers_pci_error` | `src/drivers/pci/error.rs` | `NonosExtraction.ModDriversPciError` | `PciErrorRefinement` |
| `drivers_pci_types_bar` | `src/drivers/pci/types/bar.rs` | `NonosExtraction.ModDriversPciTypesBar` | `PciBarPresentRefinement` |
| `drivers_pci_vmd_domain_bus` | `src/drivers/pci/vmd/domain/bus.rs` | `NonosExtraction.ModDriversPciVmdDomainBus` | `VmdBusStartRefinement` |
| `fs_blockfs_dir_block` | `src/fs/blockfs/dir_block.rs` | `NonosExtraction.ModFsBlockfsDirBlock` | `DirEntryAtRefinement` |
| `fs_blockfs_dir_block_header` | `src/fs/blockfs/dir_block_header.rs` | `NonosExtraction.ModFsBlockfsDirBlockHeader` | `DirRecordBoundsRefinement` |
| `hardware_ahci_capsule_client_status_map` | `src/hardware/ahci_capsule/client/status_map.rs` | `NonosExtraction.ModHardwareAhciCapsuleClientStatusMap` | `AhciStatusRefinement` |
| `hardware_block_device_gpt_layout` | `src/hardware/block_device/gpt/layout.rs` | `NonosExtraction.ModHardwareBlockDeviceGptLayout` | `GptExtentEndRefinement` |
| `hardware_block_device_gpt_window` | `src/hardware/block_device/gpt/window.rs` | `NonosExtraction.ModHardwareBlockDeviceGptWindow` | `GptPlanAtRefinement` |
| `hardware_block_device_store_copy_span` | `src/hardware/block_device/store_copy/span.rs` | `NonosExtraction.ModHardwareBlockDeviceStoreCopySpan` | `StoreSpanRefinement` |
| `hardware_block_device_volume_rule` | `src/hardware/block_device/volume_rule.rs` | `NonosExtraction.ModHardwareBlockDeviceVolumeRule` | `VolumeInsideRefinement` |
| `hardware_boot_census_rule` | `src/hardware/boot_census/rule.rs` | `NonosExtraction.ModHardwareBootCensusRule` | `BootCensusRuleRefinement` |
| `hardware_broker_acpi_late_bars` | `src/hardware/broker/acpi/late_bars.rs` | `NonosExtraction.ModHardwareBrokerAcpiLateBars` | `LateBarsRefinement` |
| `hardware_broker_acpi_loaded_rule` | `src/hardware/broker/acpi/loaded_rule.rs` | `NonosExtraction.ModHardwareBrokerAcpiLoadedRule` | `LoadedAdmitRefinement` |
| `hardware_broker_acpi_platform_event` | `src/hardware/broker/acpi/platform_event.rs` | `NonosExtraction.ModHardwareBrokerAcpiPlatformEvent` | `PlatformEventDecodeRefinement` |
| `hardware_broker_acpi_rule_bridge` | `src/hardware/broker/acpi/rule/bridge.rs` | `NonosExtraction.ModHardwareBrokerAcpiRuleBridge` | `BridgeRoutingRefinement` |
| `hardware_broker_acpi_same_group` | `src/hardware/broker/acpi/same_group.rs` | `NonosExtraction.ModHardwareBrokerAcpiSameGroup` | `SameHolderRefinement` |
| `hardware_broker_acpi_sleep_request` | `src/hardware/broker/acpi/sleep_request.rs` | `NonosExtraction.ModHardwareBrokerAcpiSleepRequest` | `SleepRequestCompareRefinement` |
| `hardware_broker_acpi_slot_wire` | `src/hardware/broker/acpi/slot_wire.rs` | `NonosExtraction.ModHardwareBrokerAcpiSlotWire` | `SlotWireRegisterRefinement` |
| `hardware_broker_acpi_table_allow` | `src/hardware/broker/acpi/table_allow.rs` | `NonosExtraction.ModHardwareBrokerAcpiTableAllow` | `AcpiTableAllowRefinement` |
| `hardware_broker_acpi_table_check` | `src/hardware/broker/acpi/table_check.rs` | `NonosExtraction.ModHardwareBrokerAcpiTableCheck` | `AcpiTableCheckRefinement` |
| `hardware_broker_bootfb_cover_rule` | `src/hardware/broker/bootfb/cover_rule.rs` | `NonosExtraction.ModHardwareBrokerBootfbCoverRule` | `BootfbPagesRefinement` |
| `hardware_broker_claim_scanout_rule` | `src/hardware/broker/claim/scanout_rule.rs` | `NonosExtraction.ModHardwareBrokerClaimScanoutRule` | `ScanoutAdmitRefinement` |
| `hardware_broker_claim_stage_rule` | `src/hardware/broker/claim/stage_rule.rs` | `NonosExtraction.ModHardwareBrokerClaimStageRule` | `ClaimGoneRefinement` |
| `hardware_broker_claim_wipe_bits_rule` | `src/hardware/broker/claim/wipe/bits_rule.rs` | `NonosExtraction.ModHardwareBrokerClaimWipeBitsRule` | `WipeNotReadyRefinement` |
| `hardware_broker_claim_wipe_due_rule` | `src/hardware/broker/claim/wipe/due_rule.rs` | `NonosExtraction.ModHardwareBrokerClaimWipeDueRule` | `WipePendingRefinement` |
| `hardware_broker_claim_wipe_method_rule` | `src/hardware/broker/claim/wipe/method_rule.rs` | `NonosExtraction.ModHardwareBrokerClaimWipeMethodRule` | `WipeMethodRefinement` |
| `hardware_broker_confine_acs_layout` | `src/hardware/broker/confine/acs_layout.rs` | `NonosExtraction.ModHardwareBrokerConfineAcsLayout` | `AcsLayoutRefinement` |
| `hardware_broker_confine_acs_rule` | `src/hardware/broker/confine/acs_rule.rs` | `NonosExtraction.ModHardwareBrokerConfineAcsRule` | `AcsRedirectsRefinement` |
| `hardware_broker_confine_iova_holes` | `src/hardware/broker/confine/iova_holes.rs` | `NonosExtraction.ModHardwareBrokerConfineIovaHoles` | `IovaFirstFitRefinement`, `IovaGiveBackLoopRefinement`, `IovaInsertAtRefinement`, `IovaMergePrevRefinement`, `IovaSplitRefinement` |
| `hardware_broker_confine_iova_space` | `src/hardware/broker/confine/iova_space.rs` | `NonosExtraction.ModHardwareBrokerConfineIovaSpace` | `IovaPlaceRefinement` |
| `hardware_broker_confine_virtio_rule` | `src/hardware/broker/confine/virtio_rule.rs` | `NonosExtraction.ModHardwareBrokerConfineVirtioRule` | `VirtioAdmitRefinement` |
| `hardware_broker_dma_acpi_stop` | `src/hardware/broker/dma/acpi_stop.rs` | `NonosExtraction.ModHardwareBrokerDmaAcpiStop` | `AcpiDmaStopRefinement` |
| `hardware_broker_dma_import_rule` | `src/hardware/broker/dma/import/rule.rs` | `NonosExtraction.ModHardwareBrokerDmaImportRule` | `DmaImportAdmitRefinement` |
| `hardware_broker_external_range` | `src/hardware/broker/external_range.rs` | `NonosExtraction.ModHardwareBrokerExternalRange` | `ExternalRangeBehindRefinement` |
| `hardware_broker_irq_bind_msi_layout` | `src/hardware/broker/irq/bind/msi_layout.rs` | `NonosExtraction.ModHardwareBrokerIrqBindMsiLayout` | `MsiRegLayoutRefinement` |
| `hardware_broker_legacy_compat` | `src/hardware/broker/legacy/compat.rs` | `NonosExtraction.ModHardwareBrokerLegacyCompat` | `LegacyIdeRefinement` |
| `hardware_broker_mmio_cache` | `src/hardware/broker/mmio/cache.rs` | `NonosExtraction.ModHardwareBrokerMmioCache` | `MmioCacheRuleRefinement` |
| `hardware_broker_mmio_forbidden` | `src/hardware/broker/mmio/forbidden.rs` | `NonosExtraction.ModHardwareBrokerMmioForbidden` | `MmioIsRamRefinement`, `MmioTouchesRefinement` |
| `hardware_broker_pci_command` | `src/hardware/broker/pci/command.rs` | `NonosExtraction.ModHardwareBrokerPciCommand` | `PciCommandValueRefinement` |
| `hardware_broker_pci_quirk_bits_writable` | `src/hardware/broker/pci/quirk_bits/writable.rs` | `NonosExtraction.ModHardwareBrokerPciQuirkBitsWritable` | `QuirkWritableRefinement`, `XhciRouteRefinement` |
| `hardware_broker_pio_overlap` | `src/hardware/broker/pio/overlap.rs` | `NonosExtraction.ModHardwareBrokerPioOverlap` | `PioMeetsRefinement` |
| `hardware_broker_reserved_wire` | `src/hardware/broker/reserved/wire.rs` | `NonosExtraction.ModHardwareBrokerReservedWire` | `ReservedValidRefinement` |
| `hardware_broker_va_window` | `src/hardware/broker/va_window.rs` | `NonosExtraction.ModHardwareBrokerVaWindow` | `VaWindowFitRefinement`, `VaWindowInsertAtRefinement`, `VaWindowMergeNextRefinement`, `VaWindowMergePrevRefinement`, `VaWindowSplitRefinement` |
| `hardware_inventory_classify_network` | `src/hardware/inventory/classify_network.rs` | `NonosExtraction.ModHardwareInventoryClassifyNetwork` | `ClassifyNetVendorRefinement` |
| `hardware_inventory_classify_serial_bus` | `src/hardware/inventory/classify_serial_bus.rs` | `NonosExtraction.ModHardwareInventoryClassifySerialBus` | `ClassifySerialRefinement` |
| `hardware_nvme_capsule_client_status_map` | `src/hardware/nvme_capsule/client/status_map.rs` | `NonosExtraction.ModHardwareNvmeCapsuleClientStatusMap` | `NvmeStatusRefinement` |
| `hardware_virtio_blk_capsule_client_status_map` | `src/hardware/virtio_blk_capsule/client/status_map.rs` | `NonosExtraction.ModHardwareVirtioBlkCapsuleClientStatusMap` | `VirtioBlkStatusRefinement` |
| `kernel_core_init_framebuffer_hidpi` | `src/kernel_core/init/framebuffer/hidpi.rs` | `NonosExtraction.ModKernelCoreInitFramebufferHidpi` | `HidpiPlausibleRefinement`, `HidpiScaleRefinement` |
| `kernel_core_process_spawn_capsule_spawn_from_vfs_load_bound_rule` | `src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound_rule.rs` | `NonosExtraction.ModKernelCoreProcessSpawnCapsuleSpawnFromVfsLoadBoundRule` | `LocalBuildRefinement` |
| `kernel_core_process_spawn_capsule_spawn_runner_lab_net` | `src/kernel_core/process_spawn/capsule_spawn/runner/lab_net.rs` | `NonosExtraction.ModKernelCoreProcessSpawnCapsuleSpawnRunnerLabNet` | `LabNetRefinement` |
| `kernel_core_surface_registry_share_rights_rule` | `src/kernel_core/surface_registry/share/rights_rule.rs` | `NonosExtraction.ModKernelCoreSurfaceRegistryShareRightsRule` | `SurfaceShareGrantLoopRefinement` |
| `memory_paging_constants_align_funcs` | `src/memory/paging/constants/align_funcs.rs` | `NonosExtraction.ModMemoryPagingConstantsAlignFuncs` | `PagesNeededRefinement` |
| `memory_phys_quarantine_rule` | `src/memory/phys/quarantine_rule.rs` | `NonosExtraction.ModMemoryPhysQuarantineRule` | `QuarantineRuleRefinement` |
| `memory_phys_usable_runs` | `src/memory/phys/usable_runs.rs` | `NonosExtraction.ModMemoryPhysUsableRuns` | `UsableRunsRefinement` |
| `memory_phys_usable_span` | `src/memory/phys/usable_span.rs` | `NonosExtraction.ModMemoryPhysUsableSpan` | `UsableWholeFramesRefinement` |
| `process_caps_rule` | `src/process/caps/rule.rs` | `NonosExtraction.ModProcessCapsRule` | `CapsFateRefinement`, `CapsRuleRefinement`, `CapsSettleRefinement` |
| `process_core_table_pid_alloc` | `src/process/core/table/pid_alloc.rs` | `NonosExtraction.ModProcessCoreTablePidAlloc` | `PidChooseRefinement` |
| `process_exit_fault_select` | `src/process/exit/fault_select.rs` | `NonosExtraction.ModProcessExitFaultSelect` | `FaultSelectRefinement` |
| `process_foreign_peer_prot` | `src/process/foreign/peer_prot.rs` | `NonosExtraction.ModProcessForeignPeerProt` | `PeerProtRefinement` |
| `security_capsule_measure_kind` | `src/security/capsule_measure/kind.rs` | `NonosExtraction.ModSecurityCapsuleMeasureKind` | `LocalBuildRefinement` |
| `security_dev_grants_grant_rule` | `src/security/dev_grants/grant_rule.rs` | `NonosExtraction.ModSecurityDevGrantsGrantRule` | `DevGrantRefinement` |
| `security_dev_roots_pending_rule` | `src/security/dev_roots/pending_rule.rs` | `NonosExtraction.ModSecurityDevRootsPendingRule` | `DevRootConsentRefinement` |
| `security_dev_roots_seal_order` | `src/security/dev_roots/seal_order.rs` | `NonosExtraction.ModSecurityDevRootsSealOrder` | `SealOrderRefinement` |
| `security_entropy_capsule_client_ask_rule` | `src/security/entropy_capsule/client/ask_rule.rs` | `NonosExtraction.ModSecurityEntropyCapsuleClientAskRule` | `EntropyAskRuleRefinement` |
| `security_hardening_spectre_mitigations_cpu_apply` | `src/security/hardening/spectre_mitigations/cpu_apply.rs` | `NonosExtraction.ModSecurityHardeningSpectreMitigationsCpuApply` | `SpecCtrlBitsRefinement` |
| `security_hardening_spectre_mitigations_policy` | `src/security/hardening/spectre_mitigations/policy.rs` | `NonosExtraction.ModSecurityHardeningSpectreMitigationsPolicy` | `SpectrePolicyRefinement` |
| `security_image_ceiling_rule` | `src/security/image_ceiling/rule.rs` | `NonosExtraction.ModSecurityImageCeilingRule` | `ImageCeilingGateRefinement` |
| `security_local_build_rules_admit` | `src/security/local_build/rules_admit.rs` | `NonosExtraction.ModSecurityLocalBuildRulesAdmit` | `LocalBuildRefinement` |
| `security_market_capsule_client_status_map` | `src/security/market_capsule/client/status_map.rs` | `NonosExtraction.ModSecurityMarketCapsuleClientStatusMap` | `MarketStatusRefinement` |
| `security_tpm_crb_reach_rule` | `src/security/tpm/crb/reach_rule.rs` | `NonosExtraction.ModSecurityTpmCrbReachRule` | `CrbReachRefinement` |
| `security_tpm_machine_key_bound_label` | `src/security/tpm/machine_key/bound_label.rs` | `NonosExtraction.ModSecurityTpmMachineKeyBoundLabel` | `BoundLabelRefinement` |
| `security_tpm_owner_seal_plan` | `src/security/tpm/owner/seal_plan.rs` | `NonosExtraction.ModSecurityTpmOwnerSealPlan` | `SealPlanRefinement` |
| `security_tpm_quote_digest` | `src/security/tpm/quote/digest.rs` | `NonosExtraction.ModSecurityTpmQuoteDigest` | `QuoteDigestFoldRefinement` |
| `security_tpm_transport_ident_rule` | `src/security/tpm/transport/ident_rule.rs` | `NonosExtraction.ModSecurityTpmTransportIdentRule` | `TpmIdentRuleRefinement` |
| `security_tpm_transport_tpm2_table` | `src/security/tpm/transport/tpm2_table.rs` | `NonosExtraction.ModSecurityTpmTransportTpm2Table` | `Tpm2TableSumRefinement` |
| `security_zerostate_keep_rule` | `src/security/zerostate/keep_rule.rs` | `NonosExtraction.ModSecurityZerostateKeepRule` | `ZerostateErasesRefinement` |
| `sys_apic_local_calibrate_sane` | `src/sys/apic/local_calibrate/sane.rs` | `NonosExtraction.ModSysApicLocalCalibrateSane` | `TscSaneRefinement` |
| `syscall_dispatch_router_microkernel_ops_ops1` | `src/syscall/dispatch/router/microkernel_ops/ops1.rs` | `NonosExtraction.ModSyscallDispatchRouterMicrokernelOpsOps1` | `RouterOps1Refinement` |
| `syscall_dispatch_router_surface_handlers_cap` | `src/syscall/dispatch/router/surface_handlers/cap.rs` | `NonosExtraction.ModSyscallDispatchRouterSurfaceHandlersCap` | `SurfaceCapSlicesRefinement` |
| `syscall_microkernel_acpi_owner_gate` | `src/syscall/microkernel/acpi/owner_gate.rs` | `NonosExtraction.ModSyscallMicrokernelAcpiOwnerGate` | `AcpiOwnerOnlyRefinement` |
| `syscall_microkernel_capability_decide` | `src/syscall/microkernel/capability/decide.rs` | `NonosExtraction.ModSyscallMicrokernelCapabilityDecide` | `CapDecideRefinement` |
| `syscall_microkernel_data_name_shape` | `src/syscall/microkernel/data/name_shape.rs` | `NonosExtraction.ModSyscallMicrokernelDataNameShape` | `DataNameShapeRefinement` |
| `syscall_microkernel_install_source_kinds` | `src/syscall/microkernel/install_source_kinds.rs` | `NonosExtraction.ModSyscallMicrokernelInstallSourceKinds` | `InstallFirmwareKindRefinement` |
| `syscall_microkernel_job_decide` | `src/syscall/microkernel/job_decide.rs` | `NonosExtraction.ModSyscallMicrokernelJobDecide` | `JobDecideRefinement` |
| `thought_grant_check` | `src/thought/grant/check.rs` | `NonosExtraction.ModThoughtGrantCheck` | `GrantCheckRefinement` |
| `thought_grant_narrow` | `src/thought/grant/narrow.rs` | `NonosExtraction.ModThoughtGrantNarrow` | `GrantNarrowLoopRefinement` |
| `thought_grant_recall` | `src/thought/grant/recall.rs` | `NonosExtraction.ModThoughtGrantRecall` | `GrantRecallRefinement` |
| `thought_kv_fork` | `src/thought/kv/fork.rs` | `NonosExtraction.ModThoughtKvFork` | `KvForkBumpRefinement` |
| `thought_kv_free` | `src/thought/kv/free.rs` | `NonosExtraction.ModThoughtKvFree` | `KvReleaseBaseRefinement` |
| `thought_kv_write` | `src/thought/kv/write.rs` | `NonosExtraction.ModThoughtKvWrite` | `KvWriteBaseRefinement` |
| `userspace_capsule_linux_terminal_tier` | `src/userspace/capsule_linux/terminal/tier.rs` | `NonosExtraction.ModUserspaceCapsuleLinuxTerminalTier` | `TerminalTierRefinement` |
