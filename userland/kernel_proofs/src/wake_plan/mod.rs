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

/*
 * When a CPU one-shot timer fires next, and whether a firing is the
 * scheduler tick or the deadline of only a sleeper. The pure rule of the kernel is
 * included by path.
 *
 * Before it the timer was periodic at 100 Hz and sleepers were swept only on
 * the tick, so every timed wait ended on a 10 ms boundary: a frame paced
 * every 16 ms woke at 20, and the City showed 47 frames a second under KVM
 * while it painted 203.
 */

#[path = "../../../../src/arch/x86_64/interrupt/apic/preemption/wake_plan.rs"]
pub mod plan;
mod tests;
