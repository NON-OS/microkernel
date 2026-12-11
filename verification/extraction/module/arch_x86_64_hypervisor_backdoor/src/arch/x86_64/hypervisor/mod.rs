// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/hypervisor/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/x86_64/hypervisor/backdoor.rs"]
pub mod backdoor;

#[path = "../../../../../../../../src/arch/x86_64/hypervisor/backdoor_rule.rs"]
pub mod backdoor_rule;

#[path = "../../../../../../../../src/arch/x86_64/hypervisor/classify.rs"]
pub mod classify;

#[path = "../../../../../../../../src/arch/x86_64/hypervisor/guest.rs"]
pub mod guest;

#[path = "../../../../../../../../src/arch/x86_64/hypervisor/leaves.rs"]
pub mod leaves;

#[path = "../../../../../../../../src/arch/x86_64/hypervisor/probe.rs"]
pub mod probe;

#[path = "../../../../../../../../src/arch/x86_64/hypervisor/state.rs"]
pub mod state;

#[path = "../../../../../../../../src/arch/x86_64/hypervisor/vendor.rs"]
pub mod vendor;

pub use backdoor::{backdoor, backdoor_present, BackdoorError};
pub use classify::classify;
pub use guest::Guest;
pub use leaves::{Leaves, LEAF_BASE};
pub use state::{current, hyperv_abi};
pub use vendor::Hypervisor;
