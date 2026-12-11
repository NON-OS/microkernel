// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/encryption/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/memory/encryption/api.rs"]
pub mod api;

#[path = "../../../../../../../src/memory/encryption/cbit_validate.rs"]
pub mod cbit_validate;

#[path = "../../../../../../../src/memory/encryption/detect.rs"]
pub mod detect;

#[path = "../../../../../../../src/memory/encryption/error.rs"]
pub mod error;

#[path = "../../../../../../../src/memory/encryption/msr.rs"]
pub mod msr;

#[path = "../../../../../../../src/memory/encryption/sme/mod.rs"]
pub mod sme;

#[path = "../../../../../../../src/memory/encryption/tme.rs"]
pub mod tme;

#[path = "../../../../../../../src/memory/encryption/types.rs"]
pub mod types;

pub use api::{decrypt_region, encrypt_region, get_encryption_stats, init_memory_encryption, is_encryption_enabled};
pub use cbit_validate::validate_c_bit_position;
pub use detect::{detect_encryption_support, get_encryption_mask};
pub use error::{MemEncryptionError, MemEncryptionResult};
pub use sme::is_page_encrypted;
pub use sme::{enable_sme, init_sme, sme_decrypt_page, sme_encrypt_page};
pub use tme::{enable_tme, get_tme_keyid_bits, init_tme};
pub use types::{EncryptionCapability, EncryptionStatus, MemEncryption};
