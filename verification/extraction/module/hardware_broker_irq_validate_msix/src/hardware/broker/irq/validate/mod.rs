// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/irq/validate/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/hardware/broker/irq/validate/msix.rs"]
pub mod msix;

#[path = "../../../../../../../../../src/hardware/broker/irq/validate/msix_view.rs"]
pub mod msix_view;

pub(super) use msix::validate_msix_request;
pub(super) use msix_view::MsixHandleView;
