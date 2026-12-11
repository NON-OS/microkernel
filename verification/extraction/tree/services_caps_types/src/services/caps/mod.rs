// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/services/caps/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/services/caps/types.rs"]
pub mod types;

pub use types::{ServiceCap, CAP_ADMIN, CAP_APPS, CAP_CRYPTO, CAP_DISPLAY, CAP_DRIVER, CAP_ENTROPY, CAP_INPUT, CAP_KEYRING, CAP_MEMORY, CAP_NET, CAP_PROCESS, CAP_STORAGE, CAP_VFS};
