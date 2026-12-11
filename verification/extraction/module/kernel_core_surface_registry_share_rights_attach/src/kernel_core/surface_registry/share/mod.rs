// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/kernel_core/surface_registry/share/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/kernel_core/surface_registry/share/rights_attach.rs"]
pub mod rights_attach;

#[path = "../../../../../../../../src/kernel_core/surface_registry/share/rights_rule.rs"]
pub mod rights_rule;

pub(crate) use rights_rule::share_write;
