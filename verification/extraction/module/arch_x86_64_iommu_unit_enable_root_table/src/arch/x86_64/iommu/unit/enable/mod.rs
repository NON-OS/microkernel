// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/unit/enable/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/unit/enable/root_table.rs"]
pub mod root_table;

pub use root_table::install_root_table;
