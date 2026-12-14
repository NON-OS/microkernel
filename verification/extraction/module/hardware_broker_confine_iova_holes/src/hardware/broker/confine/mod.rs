// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/confine/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/confine/iova_holes.rs"]
pub mod iova_holes;

#[path = "../../../../../../../../src/hardware/broker/confine/iova_space.rs"]
pub mod iova_space;

#[path = "../../../../../../../../src/hardware/broker/confine/run_insert.rs"]
pub mod run_insert;

#[path = "../../../../../../../../src/hardware/broker/confine/run_split.rs"]
pub mod run_split;
