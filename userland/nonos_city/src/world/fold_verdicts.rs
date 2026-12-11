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
//! What the work came to: tests run on a task, builds shipped.

use alloc::string::{String, ToString};

use nonos_eventlog::{BuildDone, TestRun};

use super::city::{keep_last, City, SHIPS_KEPT};
use super::landmarks::Ship;
use super::parts::Task;

impl City {
    pub(crate) fn test_run(&mut self, t: u64, e: &TestRun<'_>) {
        let task = self.tasks.entry(e.task).or_insert_with(|| Task::new(0, String::new()));
        task.passed = e.passed;
        task.failed = e.failed;
        task.sealed |= e.sealed;
        task.tested_ms = Some(t);
    }

    pub(crate) fn build_done(&mut self, t: u64, e: &BuildDone<'_>) {
        let ship =
            Ship { t_ms: t, ok: e.ok, sealed: e.receipt != [0; 32], target: e.target.to_string() };
        keep_last(&mut self.ships, ship, SHIPS_KEPT);
    }
}
