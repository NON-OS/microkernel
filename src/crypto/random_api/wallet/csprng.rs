// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The wallet entropy pool seeded-generator share: appends 64 bytes
//! from the seeded RNG, refusing before it is seeded, and wipes the copy.

use super::pool::EntropyPool;
use crate::crypto::error::{CryptoError, CryptoResult};
use crate::crypto::util::rng;

/// The seeded generator share of the pool; refused before it is seeded,
/// since the other sources of the pool are timing and system state.
pub(super) fn collect(pool: &mut EntropyPool) -> CryptoResult<()> {
    let mut rng_bytes = [0u8; 64];
    rng::fill_random_bytes_secure(&mut rng_bytes).map_err(|_| CryptoError::InsufficientEntropy)?;
    pool.append(&rng_bytes);
    zeroize(&mut rng_bytes);
    Ok(())
}

fn zeroize(bytes: &mut [u8]) {
    crate::crypto::util::constant_time::secure_zero(bytes);
}
