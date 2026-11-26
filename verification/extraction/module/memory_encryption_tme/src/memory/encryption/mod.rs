// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../src/memory/encryption/error.rs"]
pub mod error;

#[path = "../../../../../../../src/memory/encryption/tme.rs"]
pub mod tme;

#[path = "../../../../../../../src/memory/encryption/types.rs"]
pub mod types;

pub use error::{MemEncryptionError, MemEncryptionResult};
pub use tme::is_tme_enabled;
pub use tme::{enable_tme, get_mktme_keyid_partitioning, get_tme_keyid_bits, init_tme};
pub use types::{EncryptionCapability, EncryptionStatus, MemEncryption};
