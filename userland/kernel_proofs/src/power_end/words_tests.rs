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

//! Which CPUs a shootdown round no longer waits for.

use super::cpu::types::CpuState;

#[test]
fn a_round_waits_for_every_cpu_but_one_that_never_runs_again() {
    for (state, never) in [
        (CpuState::Offline, true),
        (CpuState::Starting, false),
        (CpuState::Online, false),
        (CpuState::GoingOffline, false),
        (CpuState::Halted, true),
    ] {
        assert_eq!(state.never_answers(), never, "{state:?}");
        assert_eq!(CpuState::from(state as u8), state);
    }
}
