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
//! A model split across files as llama.cpp gguf-split writes it: every
//! part a GGUF file of its own, numbered by `split.no` of `split.count`,
//! the first holding the model metadata and `split.tensors.count`. The
//! engine sees the parts laid out one after another, each starting at the
//! next multiple of `PART_ALIGN`, so the offset of a tensor is its part start
//! plus its offset in the part, and a host reading the parts as one span
//! keeps the offsets of every part aligned.

use super::cursor::GgufError;
use super::file::Gguf;
use alloc::vec::Vec;

pub const PART_ALIGN: u64 = 64 << 10;

impl Gguf {
    /// How many files the model is split across: 1 for a whole file.
    pub fn part_count(&self) -> Result<u16, GgufError> {
        match self.int(b"split.count") {
            Ok(n) => u16::try_from(n).ok().filter(|n| *n > 0).ok_or(GgufError::Malformed),
            Err(_) => Ok(1),
        }
    }

    /// Where each part starts, given the length of every part in order.
    pub fn part_starts(lens: &[u64]) -> Vec<u64> {
        let mut at = 0u64;
        lens.iter()
            .map(|len| {
                let start = at;
                at = (at + len).div_ceil(PART_ALIGN) * PART_ALIGN;
                start
            })
            .collect()
    }

    /// The model the parts make, the header of each part given with its file
    /// length, in order. Refuses parts out of order, missing or extra, a
    /// tensor past the end of its file, and a tensor count other than the one
    /// the first part names.
    pub fn join(parts: Vec<(Gguf, u64)>) -> Result<Gguf, GgufError> {
        let lens: Vec<u64> = parts.iter().map(|(_, len)| *len).collect();
        let starts = Gguf::part_starts(&lens);
        let mut parts = parts.into_iter().zip(starts);
        let ((mut whole, len), _) = parts.next().ok_or(GgufError::Malformed)?;
        let count = whole.part_count()?;
        if count as usize != lens.len() || (count > 1 && whole.int(b"split.no")? != 0) {
            return Err(GgufError::Malformed);
        }
        fits(&whole, len)?;
        for (no, ((part, len), start)) in parts.enumerate() {
            if part.int(b"split.no")? != no as i128 + 1 || part.part_count()? != count {
                return Err(GgufError::Malformed);
            }
            fits(&part, len)?;
            let shift = whole.head.len();
            whole.head.extend_from_slice(&part.head);
            for mut t in part.tensors {
                t.name = t.name.start + shift..t.name.end + shift;
                t.offset += start;
                whole.tensors.push(t);
            }
        }
        match whole.int(b"split.tensors.count") {
            Ok(n) if n != whole.tensors.len() as i128 => Err(GgufError::Malformed),
            Err(_) if count > 1 => Err(GgufError::Malformed),
            _ => Ok(whole),
        }
    }
}

fn fits(g: &Gguf, len: u64) -> Result<(), GgufError> {
    match g.tensors.iter().all(|t| t.offset.checked_add(t.bytes).is_some_and(|end| end <= len)) {
        true => Ok(()),
        false => Err(GgufError::Malformed),
    }
}
