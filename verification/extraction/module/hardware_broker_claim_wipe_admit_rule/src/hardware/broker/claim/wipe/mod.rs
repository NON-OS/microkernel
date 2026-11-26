// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../src/hardware/broker/claim/wipe/admit_rule.rs"]
pub mod admit_rule;

#[path = "../../../../../../../../../src/hardware/broker/claim/wipe/phase_rule.rs"]
pub mod phase_rule;

pub(in crate::hardware::broker) use admit_rule::Admit;
