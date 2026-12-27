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

//! A watched service forgiven its restarts after a long run (forgive_rule.rs).

use core::sync::atomic::Ordering;

use super::forgive_rule::ran_well;
use super::types::CapsuleState;

impl CapsuleState {
    /// It was seen ended at `ended_ms`: a run that lasted since its last
    /// start (forgive_rule.rs) starts the restart count over.
    pub fn forgive_if_ran_well(&self, ended_ms: u64) {
        if ran_well(ended_ms.saturating_sub(self.last_exit_ms())) {
            self.restart_count.store(0, Ordering::SeqCst);
        }
    }
}
