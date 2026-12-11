// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/hypervisor/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/x86_64/hypervisor/backdoor_rule.rs"]
pub mod backdoor_rule;

#[path = "../../../../../../../../src/arch/x86_64/hypervisor/vendor.rs"]
pub mod vendor;

pub use vendor::Hypervisor;
