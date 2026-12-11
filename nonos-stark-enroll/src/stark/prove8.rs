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

//! A format 8 proof of one enrolled slot: the nine words of the gate as the
//! statement, the v3 path siblings and directions as the witness, proved at
//! format the one parameter of 8 set and encoded as its wire.

use air8::attest::{trace, AttestAir, Statement, Witness};
use stark8::stark::{prove, FORMAT8};
use stark8::wire::encode;
use stark8::Fp;

use crate::context::DEPTH;

/// The proof bytes for the slot whose gate words are `words`, from `entropy`.
pub(super) fn proof8(words: &[u64], path: &[u8], entropy: &[u8]) -> Result<Vec<u8>, String> {
    let st = Statement::from_words(words).ok_or("the gate's words are not a statement")?;
    let w = witness8(path).ok_or("path is not a depth 8 v3 trailer")?;
    let air = AttestAir::new(st);
    let t = trace(&st, &w, &air.p).ok_or("the path does not walk to the root")?;
    let proof = prove(&air, &t, &FORMAT8, entropy).map_err(|e| format!("prover refused: {e:?}"))?;
    Ok(encode(&proof))
}

/* The v3 path as the witness of format 8: the same siblings and direction bits
 * format 7 prover reads (witness.rs), in the field of stark8. */
fn witness8(path: &[u8]) -> Option<Witness> {
    let sib_end = 9 + DEPTH * 32;
    if path.len() != sib_end + DEPTH.div_ceil(8) || *path.get(8)? as usize != DEPTH {
        return None;
    }
    let siblings = (0..DEPTH)
        .map(|k| {
            super::witness::words(path.get(9 + k * 32..9 + k * 32 + 32)?).map(|w| w.map(Fp::new))
        })
        .collect::<Option<Vec<_>>>()?;
    let dirs = path.get(sib_end..)?;
    let right = (0..DEPTH).map(|k| (dirs[k / 8] >> (k % 8)) & 1 == 1).collect();
    Some(Witness { siblings, right })
}
