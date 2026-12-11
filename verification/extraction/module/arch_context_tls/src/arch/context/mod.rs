// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/context/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/arch/context/tls.rs"]
pub mod tls;

pub use tls::set_user_tls;
