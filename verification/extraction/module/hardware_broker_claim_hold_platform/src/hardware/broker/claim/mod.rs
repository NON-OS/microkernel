// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/claim/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/claim/hold_acpi.rs"]
pub mod hold_acpi;

#[path = "../../../../../../../../src/hardware/broker/claim/hold_platform.rs"]
pub mod hold_platform;

#[path = "../../../../../../../../src/hardware/broker/claim/hold_rule.rs"]
pub mod hold_rule;

#[path = "../../../../../../../../src/hardware/broker/claim/hold_tree.rs"]
pub mod hold_tree;

#[path = "../../../../../../../../src/hardware/broker/claim/hold_virt.rs"]
pub mod hold_virt;

pub(in crate::hardware::broker) use hold_rule::FIRMWARE_BOOT_FRAMEBUFFER;
