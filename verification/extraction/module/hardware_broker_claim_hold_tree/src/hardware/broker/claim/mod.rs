// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/claim/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/claim/hold_rule.rs"]
pub mod hold_rule;

#[path = "../../../../../../../../src/hardware/broker/claim/hold_tree.rs"]
pub mod hold_tree;

pub(in crate::hardware::broker) use hold_rule::FIRMWARE_BOOT_FRAMEBUFFER;
