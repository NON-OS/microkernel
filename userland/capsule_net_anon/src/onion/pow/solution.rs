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

//! When a solution counts (`meets`), and what INTRODUCE1 carries for one
//! (`PowSolution`, `extension`), encoded as trn_cell_extension_pow does,
//! integers in network order.

use nonos_equix::{Blake2b, SOLUTION_BYTES};

/// TRUNNEL_EXT_TYPE_POW, and TRUNNEL_POW_VERSION_EQUIX inside it.
const EXT_TYPE_POW: u8 = 0x02;
const POW_VERSION_EQUIX: u8 = 0x01;
/// The extension field's body: version, nonce, effort, seed head, solution.
const POW_BODY: usize = 1 + 16 + 4 + 4 + SOLUTION_BYTES;
/// The whole field as INTRODUCE1 carries it: type, length, body.
pub const EXTENSION_BYTES: usize = 2 + POW_BODY;

/// What INTRODUCE1 carries for a solved puzzle.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PowSolution {
    pub nonce: [u8; 16],
    pub effort: u32,
    /// The seed's first four bytes, so the service knows which of its two
    /// current seeds the solution is for.
    pub seed_head: [u8; 4],
    pub solution: [u8; SOLUTION_BYTES],
}

/// The INTRODUCE1 extension field for a solution, as trn_cell_extension_pow
/// encodes it: integers in network order.
pub fn extension(solution: &PowSolution) -> [u8; EXTENSION_BYTES] {
    let mut out = [0u8; EXTENSION_BYTES];
    out[0] = EXT_TYPE_POW;
    out[1] = POW_BODY as u8;
    out[2] = POW_VERSION_EQUIX;
    out[3..19].copy_from_slice(&solution.nonce);
    out[19..23].copy_from_slice(&solution.effort.to_be_bytes());
    out[23..27].copy_from_slice(&solution.seed_head);
    out[27..].copy_from_slice(&solution.solution);
    out
}

/// The effort check. Widened to 64 bits so the product cannot wrap.
pub(super) fn meets(challenge: &[u8], solution: &[u8; SOLUTION_BYTES], effort: u32) -> bool {
    let mut hash = Blake2b::new(4, &[0; 16]);
    hash.update(challenge);
    hash.update(solution);
    let mut r = [0u8; 4];
    hash.finish(&mut r);
    u64::from(u32::from_be_bytes(r)) * u64::from(effort) <= u64::from(u32::MAX)
}
