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

//! The kept wakes (`try_wake/slots.rs`), the sweep's step for one sleeper
//! (`sweep_step.rs`) and the slots that say which CPU is on which stack
//! (`selection/on_cpu_slots.rs`) of the scheduler, over loom's atomics.

#[cfg(test)]
mod slot_sync {
    pub(super) use loom::sync::atomic::{AtomicU32, Ordering};
}

#[cfg(test)]
#[path = "../../../src/process/scheduler/dispatch/try_wake/slots.rs"]
mod slots;

#[cfg(test)]
#[path = "../../../src/process/scheduler/dispatch/sweep_step.rs"]
mod sweep_step;

#[cfg(test)]
mod on_cpu_sync {
    pub(super) use loom::sync::atomic::{fence, AtomicU32, Ordering};
}

#[cfg(test)]
#[path = "../../../src/process/scheduler/selection/on_cpu_slots.rs"]
mod on_cpu_slots;

#[cfg(test)]
mod model_tests;

#[cfg(test)]
mod on_cpu_tests;
