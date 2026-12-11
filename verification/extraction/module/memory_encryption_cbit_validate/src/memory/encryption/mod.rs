// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/encryption/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/memory/encryption/cbit_validate.rs"]
pub mod cbit_validate;

#[path = "../../../../../../../src/memory/encryption/error.rs"]
pub mod error;

pub use cbit_validate::validate_c_bit_position;
pub use error::{MemEncryptionError, MemEncryptionResult};
