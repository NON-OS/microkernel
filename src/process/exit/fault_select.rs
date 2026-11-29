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


//! Which threads a fault ends, as a pure function of what the table says of
//! each, so the selection the Lean model proves (Formal/Cap/FaultGroup.lean,
//! `selects`) is this code and not a paraphrase of it.

/// Whether thread `q`, of group `q_tgid` and live or not, is one the fault
/// of `faulting`, in group `tgid`, ends: another live thread of the same
/// group. The faulting thread itself ends last, on its own path.
///
/// It takes plain `u32`, the width of `Pid`, and imports nothing, so the
/// extraction the proof runs on reads this file alone.
pub fn ends(q: u32, q_tgid: u32, q_live: bool, faulting: u32, tgid: u32) -> bool {
    q != faulting && q_tgid == tgid && q_live
}
