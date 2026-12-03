// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../src/arch/x86_64/iommu/remap/irte.rs"]
pub mod irte;

pub use irte::{destination, encode, is_present, source, vector, Irte, Route};
