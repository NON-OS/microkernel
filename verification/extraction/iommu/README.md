# `iommu`: the IOMMU table encodings

Extracts the IOMMU table encodings. The real kernel source is included via #[path]; nothing is copied or retyped.

Crate `nonos_iommu`. Charon lowers it to `iommu.llbc`; Aeneas writes the Lean
definitions to `lean/NonosExtraction/Iommu.lean`. Those files are generated and never edited.

## Entry points

- `arch::x86_64::iommu::tables::sl_pte::is_present`
- `arch::x86_64::iommu::tables::sl_pte::entry_address`
- `arch::x86_64::iommu::tables::sl_pte::leaf`
- `arch::x86_64::iommu::tables::sl_pte::table`
- `arch::x86_64::iommu::tables::sl_pte::index_for`
- `arch::x86_64::iommu::tables::sl_pte::level_span`
- `arch::x86_64::iommu::tables::sl_pte::fits_address_width`
- `arch::x86_64::iommu::tables::context::root_low`
- `arch::x86_64::iommu::tables::context::context_low`
- `arch::x86_64::iommu::tables::context::context_high`
- `arch::x86_64::iommu::tables::context::context_index`
- `arch::x86_64::iommu::tables::context::is_present`
- `arch::x86_64::iommu::tables::context::entry_address`
- `arch::x86_64::iommu::tables::context::context_domain`
- `agaw_page_table_levels`
- `agaw_context_aw`
- `arch::x86_64::iommu::regs::cap::agaw::preferred_levels`

## Proofs

- [`IommuAllSupportRefinement.lean`](../lean/NonosExtraction/IommuAllSupportRefinement.lean)
- [`IommuBackendUnsupportedFRefinement.lean`](../lean/NonosExtraction/IommuBackendUnsupportedFRefinement.lean)
- [`IommuDeviceRefinement.lean`](../lean/NonosExtraction/IommuDeviceRefinement.lean)
- [`IommuDomainIdRefinement.lean`](../lean/NonosExtraction/IommuDomainIdRefinement.lean)
- [`IommuHandoverRefinement.lean`](../lean/NonosExtraction/IommuHandoverRefinement.lean)
- [`IommuProtectionRefinement.lean`](../lean/NonosExtraction/IommuProtectionRefinement.lean)
- [`IommuRefinement.lean`](../lean/NonosExtraction/IommuRefinement.lean)
- [`IommuRegsWindowRefinement.lean`](../lean/NonosExtraction/IommuRegsWindowRefinement.lean)
- [`IommuSharedLevelsRefinement.lean`](../lean/NonosExtraction/IommuSharedLevelsRefinement.lean)
- [`IommuValidateRangeRefinement.lean`](../lean/NonosExtraction/IommuValidateRangeRefinement.lean)

## Regenerate

```
python3 tools/extraction/regen.py --only iommu --write
```

A kernel change to an included file shows up as a diff in the generated Lean; see
[the extraction README](../README.md) for the pipeline and its pins.
