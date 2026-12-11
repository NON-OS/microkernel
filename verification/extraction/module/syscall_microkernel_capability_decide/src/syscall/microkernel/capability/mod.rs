// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/syscall/microkernel/capability/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/syscall/microkernel/capability/decide.rs"]
pub mod decide;

#[path = "../../../../../../../../src/syscall/microkernel/capability/grant_rule.rs"]
pub mod grant_rule;
