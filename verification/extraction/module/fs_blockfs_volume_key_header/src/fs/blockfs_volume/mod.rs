// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/fs/blockfs_volume/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/fs/blockfs_volume/key_header.rs"]
pub mod key_header;

#[path = "../../../../../../../src/fs/blockfs_volume/plan_types.rs"]
pub mod plan_types;

pub use plan_types::{Plan, PlanError, DATA_FLOOR, MAX_IMPORTS, PLAN_LBA};
