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
//! The machine: capsules starting and ending as houses in the kernel
//! quarter, refusals striking its invisible wall, and the power plant.

use alloc::string::ToString;

use nonos_eventlog::{BoxRun, CapsuleExit, CapsuleStart, ComputeLoad, EngineStats, Refusal};

use super::city::{keep_last, City, SPARKS_KEPT};
use super::landmarks::{Capsule, Spark};
use super::layout::PLOTS;

/// How long the plant follows the last sample of an engine before the machine
/// load takes it back.
pub const ENGINE_STALE_MS: u64 = 10_000;

impl City {
    /// The house of the running capsule with this pid, the latest if a pid
    /// was reused.
    fn running(&self, pid: u32) -> Option<usize> {
        self.capsules.iter().rposition(|c| c.pid == pid && c.exited_ms.is_none())
    }

    /// The first plot no running capsule holds; when every plot is held,
    /// houses share by pid.
    fn free_plot(&self, pid: u32) -> u32 {
        let plots = (PLOTS * PLOTS) as u32;
        let held = |p: u32| self.capsules.iter().any(|c| c.plot == p && c.exited_ms.is_none());
        (0..plots).find(|p| !held(*p)).unwrap_or(pid % plots)
    }

    pub(crate) fn capsule_start(&mut self, t: u64, e: &CapsuleStart<'_>) {
        if let Some(old) = self.running(e.pid) {
            self.capsules[old].exited_ms = Some(t);
        }
        let plot = self.free_plot(e.pid);
        self.capsules.push(Capsule {
            pid: e.pid,
            name: e.capsule.to_string(),
            caps: e.caps,
            measurement: e.measurement,
            started_ms: t,
            exited_ms: None,
            killed: false,
            plot,
        });
    }

    pub(crate) fn capsule_exit(&mut self, t: u64, e: &CapsuleExit) {
        if let Some(at) = self.running(e.pid) {
            self.capsules[at].exited_ms = Some(t);
        }
    }

    pub(crate) fn refusal(&mut self, t: u64, e: &Refusal<'_>) {
        let capsule = self.running(e.pid);
        if let (Some(at), true) = (capsule, e.killed) {
            self.capsules[at].killed = true;
            self.capsules[at].exited_ms = Some(t);
        }
        self.refusals += 1;
        let spark = Spark { t_ms: t, capsule, killed: e.killed, weight: 1 };
        keep_last(&mut self.sparks, spark, SPARKS_KEPT);
    }

    pub(crate) fn box_run(&mut self, t: u64, e: &BoxRun<'_>) {
        self.boxes = e.refused;
        self.refusals += e.total() as u64;
        if e.total() > 0 {
            let spark = Spark { t_ms: t, capsule: None, killed: false, weight: e.total() };
            keep_last(&mut self.sparks, spark, SPARKS_KEPT);
        }
    }

    pub(crate) fn compute_load(&mut self, t: u64, e: &ComputeLoad) {
        let engine_live =
            self.power.from_engine && t.saturating_sub(self.power.t_ms) < ENGINE_STALE_MS;
        if !engine_live {
            self.power.load_permille = e.busy_permille;
            self.power.from_engine = false;
            self.power.t_ms = t;
            self.power.model.clear();
        }
    }

    pub(crate) fn engine_stats(&mut self, t: u64, e: &EngineStats<'_>) {
        self.power.load_permille = e.load_permille;
        self.power.from_engine = true;
        self.power.t_ms = t;
        self.power.model = e.model.to_string();
    }
}
