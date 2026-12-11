// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/interrupt/apic/idle_timer/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/interrupt/apic/idle_timer/arat_supported.rs"]
pub mod arat_supported;

#[path = "../../../../../../../../../../src/arch/x86_64/interrupt/apic/idle_timer/consts.rs"]
pub mod consts;

#[path = "../../../../../../../../../../src/arch/x86_64/interrupt/apic/idle_timer/init.rs"]
pub mod init;

#[path = "../../../../../../../../../../src/arch/x86_64/interrupt/apic/idle_timer/is_intel.rs"]
pub mod is_intel;

pub use init::init;
