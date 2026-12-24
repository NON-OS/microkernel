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

//! What a plan leaves open, a bit an issue, for one CPU to be compared with
//! another. An answer nobody could give counts as open.

use super::plan::{Bhb, Meltdown, Plan, Ssbd, V2};

/// `trampoline`: this CPU leaves for EL0 through the EPD1 trampoline.
pub(crate) fn open(plan: &Plan, trampoline: bool) -> u64 {
    u64::from(plan.v2 == V2::Vulnerable)
        | u64::from(plan.bhb == Bhb::Vulnerable) << 1
        | u64::from(plan.ssbd == Ssbd::Vulnerable) << 2
        | u64::from(plan.meltdown == Meltdown::Unknown) << 3
        | u64::from(plan.meltdown == Meltdown::Exposed && !trampoline) << 4
}
