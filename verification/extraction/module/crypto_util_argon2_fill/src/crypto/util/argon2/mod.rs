// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/util/argon2/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/crypto/util/argon2/address.rs"]
pub mod address;

#[path = "../../../../../../../../src/crypto/util/argon2/block.rs"]
pub mod block;

#[path = "../../../../../../../../src/crypto/util/argon2/fill.rs"]
pub mod fill;

#[path = "../../../../../../../../src/crypto/util/argon2/index.rs"]
pub mod index;

#[path = "../../../../../../../../src/crypto/util/argon2/memory.rs"]
pub mod memory;

#[path = "../../../../../../../../src/crypto/util/argon2/params.rs"]
pub mod params;

#[path = "../../../../../../../../src/crypto/util/argon2/segment.rs"]
pub mod segment;

#[path = "../../../../../../../../src/crypto/util/argon2/wipe.rs"]
pub mod wipe;

pub use params::{Argon2Error, Params, MAX_M_KIB, MAX_P, MAX_T, RECOMMENDED};
