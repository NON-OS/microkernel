// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/hash/blake3/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/crypto/hash/blake3/api.rs"]
pub mod api;

#[path = "../../../../../../../../src/crypto/hash/blake3/chunk.rs"]
pub mod chunk;

#[path = "../../../../../../../../src/crypto/hash/blake3/compress.rs"]
pub mod compress;

#[path = "../../../../../../../../src/crypto/hash/blake3/constants.rs"]
pub mod constants;

#[path = "../../../../../../../../src/crypto/hash/blake3/hasher.rs"]
pub mod hasher;

#[path = "../../../../../../../../src/crypto/hash/blake3/output.rs"]
pub mod output;

pub use api::{blake3_derive_key, blake3_hash, blake3_hash_xof, blake3_keyed_hash};
pub use constants::{KEY_LEN, OUT_LEN};
pub use hasher::Hasher;
pub use output::OutputReader;
pub(crate) use constants::{BLOCK_LEN, CHUNK_END, CHUNK_LEN, CHUNK_START, DERIVE_KEY_CONTEXT, DERIVE_KEY_MATERIAL, IV, KEYED_HASH, MAX_DEPTH, MSG_PERMUTATION, PARENT, ROOT};
