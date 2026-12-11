// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/remap/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/iommu/remap/ioapic_rte.rs"]
pub mod ioapic_rte;

pub use ioapic_rte::{handle_of, remappable, remappable_rte, rte_index, Line as RteLine};
