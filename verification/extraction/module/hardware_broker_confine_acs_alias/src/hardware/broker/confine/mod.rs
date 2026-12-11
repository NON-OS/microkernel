// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/confine/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/confine/acs_alias.rs"]
pub mod acs_alias;

#[path = "../../../../../../../../src/hardware/broker/confine/acs_tree.rs"]
pub mod acs_tree;
