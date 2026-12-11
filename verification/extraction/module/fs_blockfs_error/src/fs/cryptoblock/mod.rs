// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/fs/cryptoblock/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/fs/cryptoblock/constants.rs"]
pub mod constants;

#[path = "../../../../../../../src/fs/cryptoblock/error.rs"]
pub mod error;

pub use constants::{PLAIN_BLOCK_BYTES, SECTOR_BYTES};
pub use error::CryptoBlockError;
