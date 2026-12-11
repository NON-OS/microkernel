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

//! A store the proofs set by hand, recording each thing asked of it.

use super::files::{Files, Read, Size};

pub struct Fake {
    pub store: Option<(u32, bool, bool)>,
    pub size: Size,
    pub read: Read,
    pub keeping: bool,
    pub write_ok: bool,
    pub persist_ok: bool,
    pub asked: Vec<&'static str>,
}

/// A clean settled store with no file, on a boot that keeps what is written.
pub fn clean() -> Fake {
    Fake {
        store: Some((0, true, true)),
        size: Size::Absent,
        read: Read::Refused,
        keeping: true,
        write_ok: true,
        persist_ok: true,
        asked: Vec::new(),
    }
}

/// A clean store holding `bytes` as the file.
pub fn holding(bytes: &[u8]) -> Fake {
    Fake { size: Size::Is(bytes.len() as u64), read: Read::Bytes(bytes.to_vec()), ..clean() }
}

impl Files for Fake {
    fn store(&mut self) -> Option<(u32, bool, bool)> {
        self.store
    }

    fn size(&mut self) -> Size {
        self.size
    }

    fn read(&mut self, most: usize) -> Read {
        self.asked.push("read");
        match &self.read {
            Read::Bytes(b) => Read::Bytes(b[..b.len().min(most)].to_vec()),
            other => other.clone(),
        }
    }

    fn keeping(&mut self) -> bool {
        self.keeping
    }

    fn make_dirs(&mut self) {
        self.asked.push("dirs");
    }

    fn unlink(&mut self) {
        self.asked.push("unlink");
    }

    fn write(&mut self, _: &[u8]) -> bool {
        self.asked.push("write");
        self.write_ok
    }

    fn persist(&mut self) -> bool {
        self.asked.push("persist");
        self.persist_ok
    }
}
