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

//! Every live process beside every registry entry.

use alloc::vec::Vec;

use nonos_libc::{mk_thread_group, mk_uptime_ms, ATTEST_ENTRY_LEN};

use super::super::census::rule::runs;
use super::super::census::{census, is_thread, outside, Admitted, Proc};
use super::super::judge::facts::{Listed, Named, Programs, Unlisted};
use super::registry::{bytes, entries, Entry, MAX_ENTRIES};
use crate::about::data::verify::{each, name_of};

struct Seen {
    pid: u32,
    state: u8,
    uptime_ms: u64,
    caps: u64,
    name: Vec<u8>,
}

impl Seen {
    fn proc(&self) -> Proc<'_> {
        Proc {
            pid: self.pid,
            state: self.state,
            uptime_ms: self.uptime_ms,
            caps: self.caps,
            name: &self.name,
        }
    }

    fn named(&self, now_ms: Option<u64>) -> Named {
        let started_ms = now_ms.map(|now| now.saturating_sub(self.uptime_ms));
        Named { name: self.name.clone(), started_ms, caps: self.caps }
    }
}

/// `None` unless both the table and the registry were read whole. The table
/// comes first, so a program in it was recorded before the registry read.
pub(super) fn programs() -> Option<Programs> {
    let mut seen: Vec<Seen> = Vec::new();
    let whole = each(|e| {
        seen.push(Seen {
            pid: e.pid,
            state: e.state,
            uptime_ms: e.uptime_ms,
            caps: e.caps,
            name: name_of(e).to_vec(),
        });
    });
    if !whole {
        return None;
    }
    let bytes = bytes()?;
    let full = bytes.len() / ATTEST_ENTRY_LEN >= MAX_ENTRIES;
    let now = u64::try_from(mk_uptime_ms()).ok();
    seen.retain(|s| runs(&s.proc()));
    let registry = entries(&bytes);
    let in_registry = |pid: u32| registry.iter().any(|e| e.pid == pid && pid != 0);
    let held: Vec<(u32, u64)> = seen.iter().map(|s| (s.pid, s.caps)).collect();
    seen.retain(|s| in_registry(s.pid) || !is_thread(s.pid, s.caps, leader(s.pid, &held)));
    let procs: Vec<Proc<'_>> = seen.iter().map(Seen::proc).collect();
    let admitted: Vec<Admitted> = registry.iter().map(admitted).collect();
    let live = |pid: u32| seen.iter().find(|s| s.pid == pid).map(|s| s.named(now));
    Some(Programs {
        census: census(&procs, &admitted),
        listed: registry.iter().map(|e| listed(e, live(e.pid))).collect(),
        unlisted: seen
            .iter()
            .filter(|s| !in_registry(s.pid))
            .map(|s| Unlisted {
                pid: s.pid,
                caps: s.caps,
                why: outside(&s.proc()),
                named: s.named(now),
            })
            .collect(),
        full,
    })
}

/// The process that leads the thread group of `pid`, with what it holds.
fn leader(pid: u32, held: &[(u32, u64)]) -> Option<(u32, u64)> {
    let of = u32::try_from(mk_thread_group(pid)).ok()?;
    held.iter().find(|h| h.0 == of).copied()
}

fn admitted(e: &Entry) -> Admitted {
    Admitted { pid: e.pid, caps: e.caps, authority: e.authority }
}

fn listed(e: &Entry, live: Option<Named>) -> Listed {
    Listed { pid: e.pid, measurement: e.measurement, caps: e.caps, authority: e.authority, live }
}
