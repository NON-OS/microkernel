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
//! The file ranges a set of tensors occupies, adjacent ones merged, so a
//! layer reads in as few requests as its layout allows.

use super::TensorRef;
use alloc::vec::Vec;

/// Tensors closer than this are read as one range, the gap with them:
/// GGUF pads each tensor to its alignment, and a few bytes of padding cost
/// less than a second request.
const MERGE_GAP: u64 = 4096;

pub fn ranges(tensors: &[TensorRef]) -> Vec<(u64, u64)> {
    let mut spans: Vec<(u64, u64)> = tensors.iter().map(|t| (t.offset, t.end())).collect();
    spans.sort_unstable();
    let mut out: Vec<(u64, u64)> = Vec::new();
    for (start, end) in spans {
        match out.last_mut() {
            Some(last) if start <= last.1 + MERGE_GAP => last.1 = last.1.max(end),
            _ => out.push((start, end)),
        }
    }
    out
}
