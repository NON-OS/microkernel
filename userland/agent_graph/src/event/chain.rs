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

//! Writing records in order, and reading a log back with every link checked.

use alloc::vec::Vec;

use super::kind::Event;
use super::record::Record;

/// The end of a log: the next record number and the link it must name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Log {
    pub next: u64,
    pub head: [u8; 32],
}

impl Log {
    /// An empty log of the graph with this hash.
    pub fn new(graph_hash: [u8; 32]) -> Log {
        Log { next: 0, head: graph_hash }
    }

    /// The next record, with this log moved past it.
    pub fn append(&mut self, task: u16, attempt: u16, event: Event) -> Record {
        let r = Record { seq: self.next, prev: self.head, task, attempt, event };
        self.next += 1;
        self.head = r.link();
        r
    }
}

/// Every record of a log of the graph with this hash, or the number of the
/// first record that is not the next one, and why.
pub fn read_log(
    graph_hash: [u8; 32],
    mut bytes: &[u8],
) -> Result<Vec<Record>, (u64, &'static str)> {
    let mut log = Log::new(graph_hash);
    let mut out = Vec::new();
    while !bytes.is_empty() {
        let (r, used) = Record::read(bytes).map_err(|why| (log.next, why))?;
        if r.seq != log.next {
            return Err((log.next, "a record is out of sequence"));
        }
        if r.prev != log.head {
            return Err((log.next, "a record does not follow the one before it"));
        }
        log.head = r.link();
        log.next += 1;
        bytes = &bytes[used..];
        out.push(r);
    }
    Ok(out)
}
