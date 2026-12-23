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

//! A NOX STARK proof from untrusted bytes, in the layout `encode` writes:
//! every element below the modulus, no count past the bytes left, and the
//! proof ending where the input does. Anything else is `None`, never a panic.

use super::types::{NoxQuery, NoxStarkProof};
use crate::field::{Fp, Fp4, P};
use crate::fri_nox::{NoxFriProof, NoxFriQuery, PairOpening};
use alloc::vec::Vec;

struct R<'a>(&'a [u8]);

impl R<'_> {
    fn take(&mut self, k: usize) -> Option<&[u8]> {
        (k <= self.0.len()).then(|| {
            let (a, b) = self.0.split_at(k);
            self.0 = b;
            a
        })
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    /// A count, at most the bytes left over the smallest item's size.
    fn n(&mut self, item: usize) -> Option<usize> {
        let n = u32::from_le_bytes(self.take(4)?.try_into().ok()?) as usize;
        (n <= self.0.len() / item).then_some(n)
    }
    fn fp(&mut self) -> Option<Fp> {
        self.u64().filter(|v| *v < P).map(Fp::from_u64)
    }
    fn fp4(&mut self) -> Option<Fp4> {
        let c = [self.fp()?, self.fp()?, self.fp()?, self.fp()?];
        Some(super::from_coords(&c))
    }
    fn list<T>(&mut self, item: usize, f: impl Fn(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let n = self.n(item)?;
        (0..n).map(|_| f(self)).collect()
    }
    fn digest(&mut self) -> Option<[u8; 32]> {
        self.take(32)?.try_into().ok()
    }
}

pub fn decode(bytes: &[u8]) -> Option<NoxStarkProof> {
    let mut r = R(bytes);
    let (trace_root, comp_root) = (r.digest()?, r.digest()?);
    let ood_frame = r.list(32, R::fp4)?;
    let comp_ood = r.list(32, R::fp4)?;
    let roots = r.list(32, R::digest)?;
    let final_layer = r.list(32, R::fp4)?;
    let pow_nonce = r.u64()?;
    let fri_queries = r.list(4, |r| {
        let layers = r.list(68, |r| {
            Some(PairOpening { a: r.fp4()?, b: r.fp4()?, path: r.list(32, R::digest)? })
        })?;
        Some(NoxFriQuery { layers })
    })?;
    let queries = r.list(16, |r| {
        Some(NoxQuery {
            trace: r.list(8, R::fp)?,
            trace_path: r.list(32, R::digest)?,
            comp: r.list(8, R::fp)?,
            comp_path: r.list(32, R::digest)?,
        })
    })?;
    let fri = NoxFriProof { roots, final_layer, pow_nonce, queries: fri_queries };
    r.0.is_empty().then_some(NoxStarkProof {
        trace_root,
        comp_root,
        ood_frame,
        comp_ood,
        fri,
        queries,
    })
}
