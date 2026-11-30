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

//! How the simulated service checks the proof of work an INTRODUCE1 carries.

use super::super::descriptor::pow_seed;
use super::super::service::PowField;
use super::World;

impl World {
    /// hs_pow_verify: the seed head names the service's seed, the nonce has
    /// not been seen, the Equi-X solution holds for the challenge, and
    /// BLAKE2b-32(challenge | solution) * effort fits in 32 bits. The effort
    /// check uses the blake2 crate, not the client's BLAKE2b; Equi-X is the
    /// nonos_equix verifier, which equix_proofs holds to Tor's own.
    pub(super) fn pow_holds(&self, p: &PowField) -> bool {
        use blake2::digest::{Update as _, VariableOutput};
        let seed = pow_seed();
        if p.seed_head != seed[..4] || self.pow_nonces.contains(&p.nonce) {
            return false;
        }
        let mut challenge = b"Tor hs intro v1\0".to_vec();
        challenge.extend_from_slice(&self.service.blinded.public);
        challenge.extend_from_slice(&seed);
        challenge.extend_from_slice(&p.nonce);
        challenge.extend_from_slice(&p.effort.to_be_bytes());
        if nonos_equix::verify(&challenge, &nonos_equix::Solution::from_bytes(&p.solution)).is_err()
        {
            return false;
        }
        let mut h = blake2::Blake2bVar::new(4).unwrap();
        h.update(&challenge);
        h.update(&p.solution);
        let mut r = [0u8; 4];
        h.finalize_variable(&mut r).unwrap();
        u64::from(u32::from_be_bytes(r)) * u64::from(p.effort) <= u64::from(u32::MAX)
    }
}
