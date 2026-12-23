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

//! A STARK under the NOX proof profile, for an AIR whose transitions are
//! written once over any field: `Fp4` challenges, one transcript chained from
//! the profile id to the query positions, and the positions shared by the DEEP
//! checks and FRI (docs/security/stark-transcripts-parameters.md). The
//! composition is committed as `split` columns of degree below the trace
//! length, so the DEEP quotient has the trace's degree and the code its rate,
//! `2^-LOG_BLOWUP`, on a domain of `2^LOG_BLOWUP` times the trace.

mod codec;
mod compose;
mod decode;
mod deep;
mod geometry;
mod ood;
mod prove;
#[cfg(test)]
mod tests;
mod trace;
mod types;
mod verify;

pub use codec::encode;
pub use decode::decode;
pub use geometry::Geometry;
pub use prove::prove;
pub use types::{NoxQuery, NoxStarkProof};
pub use verify::verify;

use crate::air::Air;
use crate::field::{Fp, Fp4};
use alloc::vec::Vec;

/// An AIR the NOX engine proves: its transition over the base field, for the
/// composition over the coset, and over `Fp4`, for the out-of-domain check.
/// Both must be the one constraint system; `transition_gen` gives both.
pub trait NoxAir: Air + Sync {
    fn transition_fp(&self, window: &[Fp], periodic: &[Fp]) -> Vec<Fp>;
    fn transition_fp4(&self, window: &[Fp4], periodic: &[Fp4]) -> Vec<Fp4>;
}

/// `a * s` for `a` in `Fp4` and `s` in the base field.
#[inline]
pub(crate) fn scale(a: Fp4, s: Fp) -> Fp4 {
    Fp4::new(a.c0.mul_base(s), a.c1.mul_base(s))
}

/// The element of `Fp4` with these base coordinates.
#[inline]
pub(crate) fn from_coords(c: &[Fp]) -> Fp4 {
    use crate::field::Fp2;
    Fp4::new(Fp2::new(c[0], c[1]), Fp2::new(c[2], c[3]))
}

/// Every inverse of `v`: one batch inversion per block, the blocks across
/// cores. The inverses are unique, so they are the ones a single batch gives.
pub(crate) fn inv_all<F: crate::field::Felt + Send + Sync>(v: &[F]) -> Vec<F> {
    const BLOCK: usize = 4096;
    let block = |b: usize| crate::poly::batch_inv(&v[b * BLOCK..((b + 1) * BLOCK).min(v.len())]);
    crate::par::map_index(v.len().div_ceil(BLOCK), block).concat()
}
