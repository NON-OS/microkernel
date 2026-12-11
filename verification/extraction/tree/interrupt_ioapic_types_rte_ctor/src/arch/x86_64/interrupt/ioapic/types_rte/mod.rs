// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/interrupt/ioapic/types_rte/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/interrupt/ioapic/types_rte/ctor.rs"]
pub mod ctor;

#[path = "../../../../../../../../../../src/arch/x86_64/interrupt/ioapic/types_rte/types.rs"]
pub mod types;

pub use types::Rte;
