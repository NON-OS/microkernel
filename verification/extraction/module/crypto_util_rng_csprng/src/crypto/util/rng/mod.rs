// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/util/rng/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/crypto/util/rng/csprng.rs"]
pub mod csprng;

pub use csprng::{ChaChaRng, RESEED_INTERVAL};
