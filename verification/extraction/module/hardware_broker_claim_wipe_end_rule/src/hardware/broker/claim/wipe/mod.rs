// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/claim/wipe/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/hardware/broker/claim/wipe/bits_rule.rs"]
pub mod bits_rule;

#[path = "../../../../../../../../../src/hardware/broker/claim/wipe/due_rule.rs"]
pub mod due_rule;

#[path = "../../../../../../../../../src/hardware/broker/claim/wipe/end_rule.rs"]
pub mod end_rule;

#[path = "../../../../../../../../../src/hardware/broker/claim/wipe/method_rule.rs"]
pub mod method_rule;

#[path = "../../../../../../../../../src/hardware/broker/claim/wipe/phase_rule.rs"]
pub mod phase_rule;
