// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/idt/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/x86_64/idt/constants.rs"]
pub mod constants;

#[path = "../../../../../../../../src/arch/x86_64/idt/entry_frame.rs"]
pub mod entry_frame;

#[path = "../../../../../../../../src/arch/x86_64/idt/entry_idt.rs"]
pub mod entry_idt;

#[path = "../../../../../../../../src/arch/x86_64/idt/entry_types.rs"]
pub mod entry_types;

pub use constants::*;
