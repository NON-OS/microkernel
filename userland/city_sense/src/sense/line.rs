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
//! One line of the log tail a look reads (sense.rs): a refusal of the
//! kernel, named from the process table when the line names only a pid, or
//! a box report, appended to the log; a line the city cannot read, counted
//! with the reason, when it carries one of the city's tags.

use alloc::string::String;

use nonos_eventlog::{BoxRun, Event, LogError, LogWriter, Refusal};

use super::{Found, Sense};
use crate::lines::{box_report, refusal};

/// Whether a line carries one of the tags the city reads.
fn tagged(line: &[u8]) -> bool {
    [&b"[CAP-DENY]"[..], b"[CAP-KILL]", b"[BOX] v=1 ", b"[BOX] v=2 "]
        .iter()
        .any(|t| line.windows(t.len()).any(|w| w == *t))
}

impl Sense {
    pub(super) fn read_line(
        &mut self,
        log: &mut LogWriter,
        t_ms: u64,
        bytes: &[u8],
        found: &mut Found,
    ) -> Result<(), LogError> {
        let Ok(line) = core::str::from_utf8(bytes) else {
            if tagged(bytes) {
                found.unread("a kernel line for the city that is not UTF-8");
            }
            return Ok(());
        };
        let (r, b) = match (refusal(line), box_report(line)) {
            (Err(why), _) | (_, Err(why)) => {
                found.unread(why);
                return Ok(());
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
        Ok(())
    }
}
