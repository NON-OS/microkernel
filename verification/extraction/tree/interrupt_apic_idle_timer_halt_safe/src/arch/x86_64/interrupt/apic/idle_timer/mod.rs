// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/interrupt/apic/idle_timer/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/interrupt/apic/idle_timer/consts.rs"]
pub mod consts;

#[path = "../../../../../../../../../../src/arch/x86_64/interrupt/apic/idle_timer/halt_safe.rs"]
pub mod halt_safe;

pub use halt_safe::halt_safe;
