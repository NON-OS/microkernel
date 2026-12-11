// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/services/` this crate reaches, each included by #[path].

pub mod caps;

pub use caps::{ServiceCap};
pub use caps::{CAP_ADMIN, CAP_APPS, CAP_CRYPTO, CAP_DISPLAY, CAP_DRIVER, CAP_INPUT, CAP_NET, CAP_VFS};
