// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/time/pit/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/time/pit/access.rs"]
pub mod access;

#[path = "../../../../../../../../../src/arch/x86_64/time/pit/command.rs"]
pub mod command;
