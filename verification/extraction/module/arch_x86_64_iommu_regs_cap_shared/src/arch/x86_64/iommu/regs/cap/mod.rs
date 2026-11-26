// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/regs/cap/agaw.rs"]
pub mod agaw;

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/regs/cap/limits.rs"]
pub mod limits;

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/regs/cap/shared.rs"]
pub mod shared;

pub use agaw::{preferred_levels, AgawLevels};
pub use limits::{domain_count, max_address_width, usable_domain_ids};
pub use shared::{all_support, shared_address_width, shared_domain_count, shared_levels};
