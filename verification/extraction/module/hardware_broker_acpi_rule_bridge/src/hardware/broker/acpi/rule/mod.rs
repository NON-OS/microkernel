// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../src/hardware/broker/acpi/rule/bridge.rs"]
pub mod bridge;

#[path = "../../../../../../../../../src/hardware/broker/acpi/rule/facts.rs"]
pub mod facts;

#[path = "../../../../../../../../../src/hardware/broker/acpi/rule/refusal.rs"]
pub mod refusal;

pub use bridge::{bridge_write, tell, Tell, ROUTING};
pub use facts::{Facts, MemKind};
pub use refusal::{Hardware, Legacy, Refusal};
