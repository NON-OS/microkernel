// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/confine/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/confine/acs_layout.rs"]
pub mod acs_layout;

#[path = "../../../../../../../../src/hardware/broker/confine/acs_rule.rs"]
pub mod acs_rule;

#[path = "../../../../../../../../src/hardware/broker/confine/acs_words.rs"]
pub mod acs_words;
