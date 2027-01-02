// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the device tree parser of the kernel. `arch::fdt` is the
//! the source of kernel mounted by `#[path]`, so the `crate::arch::fdt` paths
//! inside it resolve here exactly as they do in the kernel.

pub mod arch;

// `fdt/find/reserved_dma` names its range type by the path of the kernel.
#[path = "../../../src/memory/iommu/reserved/range.rs"]
mod reserved_range;
pub mod memory {
    pub mod iommu {
        pub mod reserved {
            pub use crate::reserved_range::ReservedRange;
        }
    }
}

#[cfg(test)]
mod blobs;
#[cfg(test)]
mod builder;
#[cfg(test)]
mod exercise;
#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod framebuffer_tree;
#[cfg(test)]
mod idle_tree;
#[cfg(test)]
mod msi_tree;
#[cfg(test)]
mod uart_tree;

#[cfg(test)]
mod acpi_tests;
#[cfg(test)]
mod aic_irq_tests;
#[cfg(test)]
mod chosen_tests;
#[cfg(test)]
mod cpu_release_tests;
#[cfg(test)]
mod dart_tests;
#[cfg(test)]
mod framebuffer_refusal_tests;
#[cfg(test)]
mod framebuffer_tests;
#[cfg(test)]
mod header_tests;
#[cfg(test)]
mod idle_hostile_tests;
#[cfg(test)]
mod idle_tests;
#[cfg(test)]
mod intx_hostile_tests;
#[cfg(test)]
mod intx_tests;
#[cfg(test)]
mod iommus_tests;
#[cfg(test)]
mod irq_tests;
#[cfg(test)]
mod layout_tests;
#[cfg(test)]
mod mailbox_tests;
#[cfg(test)]
mod msi_hostile_tests;
#[cfg(test)]
mod msi_refusal_tests;
#[cfg(test)]
mod msi_tests;
#[cfg(test)]
mod mtp_asc_tests;
#[cfg(test)]
mod mtp_left_out_tests;
#[cfg(test)]
mod mtp_part_tests;
#[cfg(test)]
mod mtp_range_tests;
#[cfg(test)]
mod mtp_sram_tests;
#[cfg(test)]
mod mtp_tests;
#[cfg(test)]
mod mutate_tests;
#[cfg(test)]
mod node_tests;
#[cfg(test)]
mod pci_tests;
#[cfg(test)]
mod platform_hostile_tests;
#[cfg(test)]
mod platform_tests;
#[cfg(test)]
mod power_tests;
#[cfg(test)]
mod psci_tests;
#[cfg(test)]
mod reserve_tests;
#[cfg(test)]
mod reserved_dma_backref_tests;
#[cfg(test)]
mod reserved_dma_hostile_tests;
#[cfg(test)]
mod reserved_dma_tests;
#[cfg(test)]
mod reserved_dma_tree;
#[cfg(test)]
mod rpi4_platform_tests;
#[cfg(test)]
mod rpi4_tests;
#[cfg(test)]
mod seed_erase_tests;
#[cfg(test)]
mod smmu_irq_tests;
#[cfg(test)]
mod smmu_tests;
#[cfg(test)]
mod structure_tests;
#[cfg(test)]
mod timer_mem_tests;
#[cfg(test)]
mod timer_rate_tests;
#[cfg(test)]
mod tpm_tests;
#[cfg(test)]
mod translate_tests;
#[cfg(test)]
mod uart_tests;
#[cfg(test)]
mod virt_tests;
#[cfg(test)]
mod virt_variant_tests;
