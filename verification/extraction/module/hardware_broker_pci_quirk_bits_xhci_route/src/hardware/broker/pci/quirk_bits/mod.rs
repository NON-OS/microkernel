// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/pci/quirk_bits/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/hardware/broker/pci/quirk_bits/ident.rs"]
pub mod ident;

#[path = "../../../../../../../../../src/hardware/broker/pci/quirk_bits/xhci_route.rs"]
pub mod xhci_route;

pub(crate) use ident::{Ident, Route};
pub(crate) use xhci_route::blocks;
