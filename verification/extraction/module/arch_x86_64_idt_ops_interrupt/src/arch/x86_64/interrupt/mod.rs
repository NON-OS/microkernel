// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/arch/x86_64/interrupt/irq_flag.rs"]
pub mod irq_flag;

pub use irq_flag::{cli, sti};
