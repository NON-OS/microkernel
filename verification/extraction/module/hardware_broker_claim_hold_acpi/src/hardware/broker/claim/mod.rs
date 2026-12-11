// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/claim/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/claim/hold_acpi.rs"]
pub mod hold_acpi;

#[path = "../../../../../../../../src/hardware/broker/claim/hold_rule.rs"]
pub mod hold_rule;

pub(in crate::hardware::broker) use hold_rule::FIRMWARE_BOOT_FRAMEBUFFER;
