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
//! Comparing one look at the process table with the last: a process that
//! appeared started, one that went ended, and the ticks between the two
//! looks give the load of the machine. The first look records everything then
//! running as started, at the moment it was seen.

use alloc::collections::BTreeMap;

use nonos_eventlog::{CapsuleExit, CapsuleStart, ComputeLoad, Event, LogError, LogWriter};

use crate::attest::Attested;
use crate::procstat::{Snapshot, STATE_ZOMBIE};

/// The exit code a city records for a process it did not start: the
/// kernel tells only a parent how its child ended.
pub const EXIT_UNKNOWN: i32 = -1;

/// How far the share of busy ticks moves, in permille, before a new load is
/// worth a record: less does not change what the city draws.
pub const LOAD_STEP: u16 = 25;
/// From this share on every change is a record, so the city crosses into a
/// brownout at the look that crossed it.
pub const LOAD_HIGH: u16 = 900;
/// How far resident memory moves, in KiB, before a new load is worth one.
pub const MEM_STEP_KB: u64 = 1024;

#[derive(Default)]
pub struct Watcher {
    /// The pids last seen alive, with the ticks of that look.
    alive: BTreeMap<u32, ()>,
    ticks: Option<(u64, u64)>,
    /// The load last written: a look whose load is no different is not one.
    written: Option<ComputeLoad>,
}

impl Watcher {
    pub fn new() -> Watcher {
        Watcher::default()
    }

    /// Appends what changed since the last look to `log` at `t_ms`; how many
    /// records that was.
    pub fn observe(
        &mut self,
        log: &mut LogWriter,
        t_ms: u64,
        snap: &Snapshot,
        attested: &BTreeMap<u32, Attested>,
    ) -> Result<u32, LogError> {
        let mut written = 0;
        let live = snap.procs.iter().filter(|p| p.state < STATE_ZOMBIE);
        let mut now = BTreeMap::new();
        for p in live {
            now.insert(p.pid, ());
            if self.alive.contains_key(&p.pid) {
                continue;
            }
            let seen = attested.get(&p.pid);
            let start = CapsuleStart {
                pid: p.pid,
                caps: seen.map_or(p.caps, |a| a.caps),
                measurement: seen.map_or([0; 32], |a| a.measurement),
                capsule: &p.name,
            };
            log.append(t_ms, &Event::CapsuleStart(start))?;
            written += 1;
        }
        for pid in self.alive.keys().filter(|pid| !now.contains_key(pid)) {
            log.append(t_ms, &Event::CapsuleExit(CapsuleExit { pid: *pid, code: EXIT_UNKNOWN }))?;
            written += 1;
        }
        if let Some(load) = self.load(snap).filter(|l| self.worth(l)) {
            log.append(t_ms, &Event::ComputeLoad(load))?;
            self.written = Some(load);
            written += 1;
        }
        self.alive = now;
        Ok(written)
    }

    /// Whether `load` differs from the one last written by what the city
    /// can show: the share by LOAD_STEP, or at all from LOAD_HIGH; the count
    /// of processes; resident memory by MEM_STEP_KB.
    fn worth(&self, load: &ComputeLoad) -> bool {
        let Some(was) = self.written else { return true };
        let busy = load.busy_permille.abs_diff(was.busy_permille);
        busy >= LOAD_STEP
            || (busy > 0 && load.busy_permille.max(was.busy_permille) >= LOAD_HIGH)
            || load.processes != was.processes
            || load.mem_kb.abs_diff(was.mem_kb) >= MEM_STEP_KB
    }

    /// The share of ticks spent running since the last look, and what is
    /// resident now; None on the first look or if no tick passed.
    fn load(&mut self, snap: &Snapshot) -> Option<ComputeLoad> {
        let last = self.ticks.replace((snap.total_ticks, snap.busy_ticks));
        let (total, busy) = last?;
        let passed = snap.total_ticks.checked_sub(total).filter(|t| *t > 0)?;
        // The boot CPU alone counts total_ticks, so the whole is that many
        // for each CPU.
        let whole = u128::from(passed) * u128::from(snap.cpus.max(1));
        let ran = u128::from(snap.busy_ticks.saturating_sub(busy)).min(whole);
        Some(ComputeLoad {
            busy_permille: (ran * 1000 / whole) as u16,
            processes: snap.procs.iter().filter(|p| p.state < STATE_ZOMBIE).count() as u32,
            mem_kb: snap.mem_total_kb.saturating_sub(snap.mem_free_kb),
        })
    }
}
