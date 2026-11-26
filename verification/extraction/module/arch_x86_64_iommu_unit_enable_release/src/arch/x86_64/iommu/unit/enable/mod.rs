// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/unit/enable/release.rs"]
pub mod release;

pub use release::{release_from_firmware, release_protected_regions, Released};
