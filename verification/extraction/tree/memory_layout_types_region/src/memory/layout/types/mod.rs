// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/layout/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/layout/types/region.rs"]
pub mod region;

#[path = "../../../../../../../../src/memory/layout/types/region_kind.rs"]
pub mod region_kind;

pub use region::Region;
pub use region_kind::RegionKind;
