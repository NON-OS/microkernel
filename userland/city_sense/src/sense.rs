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
    /// What the kernel said that was meant for the city and did not read,
    /// and why the last of it did not.
    pub unread: u32,
    pub why: Option<&'static str>,
}

impl Found {
    fn unread(&mut self, why: &'static str) {
        self.unread += 1;
        self.why = Some(why);
    }
}

/// Whether a line carries one of the tags the city reads.
fn tagged(line: &[u8]) -> bool {
    [&b"[CAP-DENY]"[..], b"[CAP-KILL]", b"[BOX] v=1 "]
        .iter()
        .any(|t| line.windows(t.len()).any(|w| w == *t))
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
            let Ok(line) = core::str::from_utf8(bytes) else {
                if tagged(bytes) {
                    found.unread("a kernel line for the city that is not UTF-8");
                }
                continue;
            };
            let (r, b) = match (refusal(line), box_report(line)) {
                (Err(why), _) | (_, Err(why)) => {
                    found.unread(why);
                    continue;
                }
                (Ok(r), Ok(b)) => (r, b),
            };
            if let Some(r) = r {
                let name =
                    r.capsule.or_else(|| self.names.get(&r.pid).map(String::as_str)).unwrap_or("");
                let e = Refusal { pid: r.pid, syscall: r.syscall, killed: r.killed, capsule: name };
                log.append(t_ms, &Event::Refusal(e))?;
                found.refusals += 1;
            } else if let Some(b) = b {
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
