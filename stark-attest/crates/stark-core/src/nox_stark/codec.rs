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

//! The bytes of a NOX STARK proof, little-endian: each list behind a `u32`
//! count, each base element in eight bytes (`decode` reads them back).

use super::types::NoxStarkProof;
use crate::field::{Fp, Fp4};
use alloc::vec::Vec;

struct W(Vec<u8>);

impl W {
    fn n(&mut self, n: usize) {
        self.0.extend_from_slice(&(n as u32).to_le_bytes());
    }
    fn fp(&mut self, v: Fp) {
        self.0.extend_from_slice(&v.value().to_le_bytes());
    }
    fn fp4(&mut self, v: Fp4) {
        v.coords().into_iter().for_each(|c| self.fp(c));
    }
    fn fp4s(&mut self, vs: &[Fp4]) {
        self.n(vs.len());
        vs.iter().for_each(|v| self.fp4(*v));
    }
    fn fps(&mut self, vs: &[Fp]) {
        self.n(vs.len());
        vs.iter().for_each(|v| self.fp(*v));
    }
    fn path(&mut self, p: &[[u8; 32]]) {
        self.n(p.len());
        p.iter().for_each(|d| self.0.extend_from_slice(d));
    }
}

pub fn encode(p: &NoxStarkProof) -> Vec<u8> {
    let mut w = W(Vec::new());
    w.0.extend_from_slice(&p.trace_root);
    w.0.extend_from_slice(&p.comp_root);
    w.fp4s(&p.ood_frame);
    w.fp4s(&p.comp_ood);
    w.path(&p.fri.roots);
    w.fp4s(&p.fri.final_layer);
    w.0.extend_from_slice(&p.fri.pow_nonce.to_le_bytes());
    w.n(p.fri.queries.len());
    for q in &p.fri.queries {
        w.n(q.layers.len());
        for o in &q.layers {
            w.fp4(o.a);
            w.fp4(o.b);
            w.path(&o.path);
        }
    }
    w.n(p.queries.len());
    for q in &p.queries {
        w.fps(&q.trace);
        w.path(&q.trace_path);
        w.fps(&q.comp);
        w.path(&q.comp_path);
    }
    w.0
}
