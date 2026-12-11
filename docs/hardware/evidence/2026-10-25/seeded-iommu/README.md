# DMAR, IVRS and `_DSM` in seeded sweeps

- **Run:** host proofs, then one boot of the Standard development image (throwaway keys) under QEMU (TCG) with `--lane iommu=amd --lane usb-tablet`: q35 with the AMD IOMMU of QEMU, so the kernel reads the QEMU IVRS through the changed walk. Not run on hardware.
- **Host result:** kernel_proofs 1691 passed, the seeded sweep 24 tests of which three are new (DMAR and IVRS at 3000 seeds each, and the IVRS span cap); acpi_aml_proofs 93 passed with one new sweep over 20000 touchpads.
- **Defect found by the IVRS sweep:** `ivhd_kind.rs` kept a range whose END (04h) lies below its START as a span. It covers no id but takes one of the 64 `MAX_SPANS` slots, so firmware with junk ranges could push real spans out. It is now dropped, as `ivhd_alias.rs` drops an inverted alias.
- **Boot result:** `[AMD-VI] IVRS present`, `IOMMU translation enabled, units=1`, every other requester id blocked; `[IOMMU] amd-vi present, enforcing=1`; the first desktop frame drawn. The only `[EXIT]` lines are the three network drivers with no card. The QEMU IVRS has no inverted range, so the inverted case is held by the host tests only.
