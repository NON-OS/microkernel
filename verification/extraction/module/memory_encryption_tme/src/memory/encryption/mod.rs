// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/encryption/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/memory/encryption/error.rs"]
pub mod error;

#[path = "../../../../../../../src/memory/encryption/msr.rs"]
pub mod msr;

#[path = "../../../../../../../src/memory/encryption/tme.rs"]
pub mod tme;

#[path = "../../../../../../../src/memory/encryption/types.rs"]
pub mod types;

pub use error::{MemEncryptionError, MemEncryptionResult};
pub use tme::{enable_tme, get_tme_keyid_bits, init_tme};
pub use types::{EncryptionCapability, EncryptionStatus, MemEncryption};
