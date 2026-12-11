// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/hardening/spectre_mitigations/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/constants.rs"]
pub mod constants;

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/cpu_apply.rs"]
pub mod cpu_apply;

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/cpuid.rs"]
pub mod cpuid;

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/cpuid_spec.rs"]
pub mod cpuid_spec;

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/ibpb.rs"]
pub mod ibpb;

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/msr.rs"]
pub mod msr;

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/policy.rs"]
pub mod policy;

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/rsb.rs"]
pub mod rsb;

pub use cpu_apply::apply_on_this_cpu;
pub use ibpb::ibpb;
pub use rsb::{rsb_clear, rsb_fill};
