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

use nonos_eventlog::{BoxRun, Event, LogError, LogWriter, Refusal};

use crate::lines::{box_report, refusal};
use crate::procstat::Snapshot;
use crate::tail::Tail;
use crate::watch::Watcher;
use crate::{attest, procstat};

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
        if let Some(snap) = procstat::parse(table) {
            found.lifecycle = self.watcher.observe(log, t_ms, &snap, &attest::parse(registry))?;
            self.remember(&snap);
        }
        let fresh = tail.map_or(&[][..], |t| self.tail.fresh(t));
        for line in fresh.split(|b| *b == b'\n').filter_map(|l| core::str::from_utf8(l).ok()) {
            if let Some(r) = refusal(line) {
                let name =
                    r.capsule.or_else(|| self.names.get(&r.pid).map(String::as_str)).unwrap_or("");
                let e = Refusal { pid: r.pid, syscall: r.syscall, killed: r.killed, capsule: name };
                log.append(t_ms, &Event::Refusal(e))?;
                found.refusals += 1;
            } else if let Some(b) = box_report(line) {
                let e = BoxRun {
                    started: b.started,
                    exit: b.exit,
                    refused: b.refused,
                    policy: b.policy,
                    preset: b.preset,
                };
                log.append(t_ms, &Event::BoxRun(e))?;
                found.boxes += 1;
            }
        }
        Ok(found)
    }

    fn remember(&mut self, snap: &Snapshot) {
        self.names = snap.procs.iter().map(|p| (p.pid, p.name.clone())).collect();
    }
}
