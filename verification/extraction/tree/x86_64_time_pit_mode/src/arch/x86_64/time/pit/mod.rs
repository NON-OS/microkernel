// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/time/pit/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/time/pit/command.rs"]
pub mod command;

#[path = "../../../../../../../../../src/arch/x86_64/time/pit/mode.rs"]
pub mod mode;
