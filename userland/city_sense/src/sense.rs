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
//! One look at the machine: the process table compared with the last, then
//! the log tail new refusal and box lines, all appended to the log at one
//! time. A deny line names only a pid; the name of the capsule comes from the
//! process table.

use alloc::collections::BTreeMap;
use alloc::string::String;

use nonos_eventlog::{LogError, LogWriter};

use crate::procstat::Snapshot;
use crate::tail::Tail;
use crate::watch::Watcher;
use crate::{attest, procstat};

mod line;

#[derive(Default)]
pub struct Sense {
    watcher: Watcher,
    tail: Tail,
    names: BTreeMap<u32, String>,
}

/// What a look found, record by record.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    pub lifecycle: u32,
    pub refusals: u32,
    pub boxes: u32,
    /// What the kernel said that was meant for the city and did not read,
    /// and why the last of it did not.
    pub unread: u32,
    pub why: Option<&'static str>,
}

impl Found {
    pub(crate) fn unread(&mut self, why: &'static str) {
        self.unread += 1;
        self.why = Some(why);
    }
}

impl Sense {
    pub fn new() -> Sense {
        Sense::default()
    }

    /// Reads what the calls returned and appends what changed. `table` is
    /// what `MkProcStat` wrote, `registry` what `MkAttestEntries` wrote
    /// (empty without AttestRead), `tail` what `MkLogTail` wrote (None
    /// without it).
    pub fn look(
        &mut self,
        log: &mut LogWriter,
        t_ms: u64,
        table: &[u8],
        registry: &[u8],
        tail: Option<&[u8]>,
    ) -> Result<Found, LogError> {
        let mut found = Found::default();
        match procstat::parse(table) {
            Some(snap) => {
                found.lifecycle =
                    self.watcher.observe(log, t_ms, &snap, &attest::parse(registry))?;
                self.remember(&snap);
            }
            None if table.is_empty() => {}
            None => found.unread("a process table this reader does not know"),
        }
        let fresh = tail.map_or(&[][..], |t| self.tail.fresh(t));
        for bytes in fresh.split(|b| *b == b'\n') {
            self.read_line(log, t_ms, bytes, &mut found)?;
        }
        Ok(found)
    }

    fn remember(&mut self, snap: &Snapshot) {
        self.names = snap.procs.iter().map(|p| (p.pid, p.name.clone())).collect();
    }
}
