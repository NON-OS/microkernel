// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/interrupt/` this crate reaches, each included by #[path].

pub mod apic;

#[path = "../../../../../../../../src/arch/x86_64/interrupt/irq_flag.rs"]
pub mod irq_flag;

pub use irq_flag::{cli, sti};
