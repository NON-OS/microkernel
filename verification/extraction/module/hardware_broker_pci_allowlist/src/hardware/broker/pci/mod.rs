// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/pci/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/pci/allowlist.rs"]
pub mod allowlist;

#[path = "../../../../../../../../src/hardware/broker/pci/change.rs"]
pub mod change;

#[path = "../../../../../../../../src/hardware/broker/pci/command.rs"]
pub mod command;

#[path = "../../../../../../../../src/hardware/broker/pci/command_bits.rs"]
pub mod command_bits;

#[path = "../../../../../../../../src/hardware/broker/pci/command_rule.rs"]
pub mod command_rule;

#[path = "../../../../../../../../src/hardware/broker/pci/quirk_bits/mod.rs"]
pub mod quirk_bits;

#[path = "../../../../../../../../src/hardware/broker/pci/types.rs"]
pub mod types;

pub use types::{PciReadError, PciReadRequest, PciWriteError, PciWriteRequest, WriteAction};
