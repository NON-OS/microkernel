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
//! The units a wave reads, in order: every layer (without its experts, for
//! a mixture of experts), then the output matrix in row chunks no larger
//! than the largest layer, so two units in memory are never more than two
//! layers' worth.

use super::{IoError, Prefetch};
use crate::model::{ranges, ModelRefs};
use alloc::vec;
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitKind {
    Layer(usize),
    /// Output rows `first..first + rows`, the logits of those tokens.
    Head {
        first: usize,
        rows: usize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub kind: UnitKind,
    /// The file ranges the unit reads, adjacent tensors merged.
    pub ranges: Vec<(u64, u64)>,
}

impl Unit {
    pub fn bytes(&self) -> u64 {
        self.ranges.iter().map(|(s, e)| e - s).sum()
    }
}

pub struct Plan {
    pub units: Vec<Unit>,
    /// The weights of the final norm, read once: they are a few kilobytes.
    pub out_norm: Vec<f32>,
    /// The largest unit, which sizes the buffers of the reader.
    pub max_unit: u64,
}

impl Plan {
    pub fn new(refs: &ModelRefs, io: &mut dyn Prefetch) -> Result<Plan, IoError> {
        let mut units: Vec<Unit> = refs
            .layers
            .iter()
            .enumerate()
            .map(|(i, l)| Unit { kind: UnitKind::Layer(i), ranges: ranges(&l.core()) })
            .collect();
        let largest = units.iter().map(Unit::bytes).max().unwrap_or(0);
        let out = refs.output;
        let per_chunk = (largest / out.row_bytes() as u64).max(1) as usize;
        let mut first = 0;
        while first < out.rows {
            let rows = per_chunk.min(out.rows - first);
            let t = out.row_range(first, rows);
            units.push(Unit {
                kind: UnitKind::Head { first, rows },
                ranges: vec![(t.offset, t.end())],
            });
            first += rows;
        }
        let mut raw = vec![0u8; refs.out_norm.bytes as usize];
        io.read_at(refs.out_norm.offset, &mut raw)?;
        let out_norm =
            raw.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        let max_unit = units.iter().map(Unit::bytes).max().unwrap_or(0);
        Ok(Plan { units, out_norm, max_unit })
    }
}
