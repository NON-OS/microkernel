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
//! Link 6, results: one outcome per sealed test, run against the ELF of link 3,
//! and the span of the event log that recorded them.

use alloc::string::String;
use alloc::vec::Vec;

use crate::consts::MAX_SEALS;
use crate::error::{Error, Place};
use crate::link::Link;
use crate::read::Reader;
use crate::values::Verdict;
use crate::write::Writer;

const AT: Place = Place::Link(Link::Results);

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Outcome {
    pub path: String,
    pub result: Verdict,
    pub duration_ms: u32,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Results {
    pub seal_root: [u8; 32],
    pub elf_digest: [u8; 32],
    pub log_id: [u8; 16],
    pub first_seq: u64,
    pub last_seq: u64,
    pub outcomes: Vec<Outcome>,
}

impl Outcome {
    fn read(r: &mut Reader<'_>) -> Result<Outcome, Error> {
        let path = r.text("path")?;
        let b = r.u8("result")?;
        let result = Verdict::of(b).ok_or(Error::Closed { at: AT, field: "result", value: b })?;
        Ok(Outcome { path, result, duration_ms: r.u32("duration_ms")? })
    }
}

impl Results {
    pub fn read(r: &mut Reader<'_>) -> Result<Results, Error> {
        let seal_root = r.fixed("seal_root")?;
        let elf_digest = r.fixed("elf_digest")?;
        let log_id = r.fixed("log_id")?;
        let first_seq = r.u64("first_seq")?;
        let last_seq = r.u64("last_seq")?;
        let n = usize::from(r.u16("count")?);
        if n > MAX_SEALS {
            return Err(Error::TooLong { at: AT, field: "count" });
        }
        let mut outcomes = Vec::with_capacity(n);
        for _ in 0..n {
            outcomes.push(Outcome::read(r)?);
        }
        Ok(Results { seal_root, elf_digest, log_id, first_seq, last_seq, outcomes })
    }

    pub fn write(&self, w: &mut Writer) -> Result<(), Error> {
        w.put(&self.seal_root);
        w.put(&self.elf_digest);
        w.put(&self.log_id);
        w.u64(self.first_seq);
        w.u64(self.last_seq);
        w.count(self.outcomes.len(), MAX_SEALS, "count")?;
        for o in &self.outcomes {
            w.text(&o.path, "path")?;
            w.u8(o.result as u8);
            w.u32(o.duration_ms);
        }
        Ok(())
    }
}
