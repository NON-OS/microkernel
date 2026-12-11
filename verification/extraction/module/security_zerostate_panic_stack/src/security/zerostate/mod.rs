// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/zerostate/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/security/zerostate/panic_plan.rs"]
pub mod panic_plan;

#[path = "../../../../../../../src/security/zerostate/panic_stack.rs"]
pub mod panic_stack;
