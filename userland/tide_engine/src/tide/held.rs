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
//! Whole units of a streamed model held in memory, read once: a mixture of
//! experts' layers are mostly experts, which stream, and the rest of each
//! layer (attention, norms, router, shared experts) is small enough to keep.
//! A wave takes a held unit from here and neither reads it nor hands its
//! buffers back.

use super::{IoError, Plan, Prefetch, SpanBuf, Spans};
use alloc::vec;
use alloc::vec::Vec;

pub struct Held {
    /// Each unit of the plan, in its order: Some when held.
    units: Vec<Option<Spans>>,
    bytes: u64,
}

impl Held {
    /// Holds the units of `plan` in its order, each that fits what is left
    /// of `budget` bytes, a larger one passed over for a later smaller one.
    pub fn load(plan: &Plan, io: &mut dyn Prefetch, budget: u64) -> Result<Held, IoError> {
        let (mut units, mut bytes) = (Vec::with_capacity(plan.units.len()), 0u64);
        for u in &plan.units {
            if bytes + u.bytes() > budget {
                units.push(None);
                continue;
            }
            let mut bufs = Vec::with_capacity(u.ranges.len());
            for &(start, end) in &u.ranges {
                let mut data = vec![0u8; (end - start) as usize];
                io.read_at(start, &mut data)?;
                bufs.push(SpanBuf { base: start, len: data.len(), bytes: data, start: 0 });
            }
            bytes += u.bytes();
            units.push(Some(Spans(bufs)));
        }
        Ok(Held { units, bytes })
    }

    /// Unit `i` bytes, when held.
    pub fn get(&self, i: usize) -> Option<&Spans> {
        self.units.get(i).and_then(Option::as_ref)
    }

    /// The bytes held.
    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    /// The units held.
    pub fn count(&self) -> usize {
        self.units.iter().filter(|u| u.is_some()).count()
    }
}
