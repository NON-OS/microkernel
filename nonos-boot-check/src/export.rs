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

//! NBEX1, one file with a boot statement, its trailer and the facts the
//! machine stated about itself. All words little endian:
//!
//! ```text
//! "NBEX1\0\0\0" | slot u8 (0 kernel, 3 loader) | root [32] | measurement [32]
//! | epoch u64 | words 9 x u64 | trailer_len u32 | trailer | facts_len u32
//! | facts, UTF-8 lines
//! ```
//!
//! The words are written so a reader sees what was proven, and are checked
//! against the root, the measurement and the epoch before the trailer is:
//! a file whose words say one thing and whose fields say another is
//! refused. The facts are what the machine said, not proven by the file.

use alloc::string::String;
use alloc::vec::Vec;

use crate::statement::{check, Slot, Statement};
use nonos_boot_measure::gate::BootError;

pub const MAGIC: &[u8; 8] = b"NBEX1\0\0\0";
/// A trailer is a path and one proof, well under this.
pub const MAX_TRAILER: usize = 1 << 18;
pub const MAX_FACTS: usize = 1 << 12;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Export {
    pub statement: Statement,
    pub trailer: Vec<u8>,
    pub facts: String,
}

/// Why a file was not checked, or did not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not an NBEX1 file, cut short, too long or with bytes after its end.
    Shape,
    /// The words are not the statement of its slot, root, measurement and epoch.
    Words,
    /// The gate of the slot refused the trailer.
    Gate(BootError),
}

pub fn encode(e: &Export) -> Vec<u8> {
    let s = &e.statement;
    let mut out = Vec::with_capacity(MAGIC.len() + 145 + e.trailer.len() + e.facts.len());
    out.extend_from_slice(MAGIC);
    out.push(s.slot.code());
    out.extend_from_slice(&s.root);
    out.extend_from_slice(&s.measurement);
    out.extend_from_slice(&s.epoch.to_le_bytes());
    s.words.iter().for_each(|w| out.extend_from_slice(&w.to_le_bytes()));
    out.extend_from_slice(&(e.trailer.len() as u32).to_le_bytes());
    out.extend_from_slice(&e.trailer);
    out.extend_from_slice(&(e.facts.len() as u32).to_le_bytes());
    out.extend_from_slice(e.facts.as_bytes());
    out
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        (self.0.len() >= n).then(|| {
            let (a, b) = self.0.split_at(n);
            self.0 = b;
            a
        })
    }
    fn u32(&mut self) -> Option<usize> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?) as usize)
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn arr(&mut self) -> Option<[u8; 32]> {
        self.take(32)?.try_into().ok()
    }
}

pub fn decode(bytes: &[u8]) -> Result<Export, Refused> {
    let mut r = Reader(bytes);
    let shape = || Refused::Shape;
    if r.take(MAGIC.len()).ok_or(Refused::Shape)? != MAGIC {
        return Err(Refused::Shape);
    }
    let slot = Slot::from_code(r.take(1).ok_or(Refused::Shape)?[0]).ok_or(Refused::Shape)?;
    let (root, measurement) = (r.arr().ok_or_else(shape)?, r.arr().ok_or_else(shape)?);
    let epoch = r.u64().ok_or_else(shape)?;
    let mut words = [0u64; 9];
    for w in words.iter_mut() {
        *w = r.u64().ok_or_else(shape)?;
    }
    let n = r.u32().filter(|&n| n <= MAX_TRAILER).ok_or_else(shape)?;
    let trailer = r.take(n).ok_or_else(shape)?.to_vec();
    let n = r.u32().filter(|&n| n <= MAX_FACTS).ok_or_else(shape)?;
    let facts = core::str::from_utf8(r.take(n).ok_or_else(shape)?).map_err(|_| Refused::Shape)?;
    if !r.0.is_empty() {
        return Err(Refused::Shape);
    }
    let statement = Statement { slot, root, measurement, epoch, words };
    Ok(Export { statement, trailer, facts: facts.into() })
}

/// The words held to the fields, then the trailer to the gate of its slot.
pub fn check_export(e: &Export) -> Result<(), Refused> {
    let s = &e.statement;
    if Statement::new(s.slot, s.root, s.measurement).as_ref() != Some(s) {
        return Err(Refused::Words);
    }
    check(s, &e.trailer).map_err(Refused::Gate)
}
