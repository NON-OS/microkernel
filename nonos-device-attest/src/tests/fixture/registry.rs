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

//! Build the device registry tree used by the enrolment fixtures.

use stark_proofs::crypto::stark::air::RATE;
use stark_proofs::crypto::stark::field::Fp;

use crate::native::commit;
use crate::params::hasher;
use crate::witness::Path;

use super::DEVICE_DEPTH;

/// A registry of device commitments, `ours` at `index`.
pub fn registry(ours: [Fp; RATE], index: usize) -> ([Fp; RATE], Path) {
    let h = hasher();
    let n = 1usize << DEVICE_DEPTH;
    let mut level: Vec<[Fp; RATE]> = (0..n)
        .map(|i| {
            commit(&[
                Fp::from_u64(1000 + i as u64),
                Fp::from_u64(7),
                Fp::from_u64(8),
                Fp::from_u64(9),
            ])
        })
        .collect();
    level[index] = ours;
    let mut siblings = Vec::new();
    let mut right = Vec::new();
    let mut at = index;
    while level.len() > 1 {
        siblings.push(level[at ^ 1]);
        right.push(at & 1 == 1);
        level = level.as_chunks::<2>().0.iter().map(|[l, r]| h.compress(l, r)).collect();
        at >>= 1;
    }
    (level[0], Path { siblings, right })
}
