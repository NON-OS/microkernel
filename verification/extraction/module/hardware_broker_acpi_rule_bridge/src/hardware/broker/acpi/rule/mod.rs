// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/acpi/rule/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/hardware/broker/acpi/rule/bridge.rs"]
pub mod bridge;

#[path = "../../../../../../../../../src/hardware/broker/acpi/rule/facts.rs"]
pub mod facts;

#[path = "../../../../../../../../../src/hardware/broker/acpi/rule/refusal.rs"]
pub mod refusal;

pub use bridge::{bridge_write, tell, Tell, ROUTING};
pub use facts::{Facts, MemKind};
pub use refusal::{Hardware, Legacy, Refusal};
