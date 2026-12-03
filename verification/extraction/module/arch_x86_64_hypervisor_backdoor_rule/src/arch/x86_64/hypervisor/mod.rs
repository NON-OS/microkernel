// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/arch/x86_64/hypervisor/backdoor_rule.rs"]
pub mod backdoor_rule;

#[path = "../../../../../../../../src/arch/x86_64/hypervisor/vendor.rs"]
pub mod vendor;

pub use vendor::Hypervisor;
