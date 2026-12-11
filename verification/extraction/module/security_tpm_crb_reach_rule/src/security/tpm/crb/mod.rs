// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/tpm/crb/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/security/tpm/crb/reach_rule.rs"]
pub mod reach_rule;

#[path = "../../../../../../../../src/security/tpm/crb/regs.rs"]
pub mod regs;
