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

//! How far one CPU bring-up got, the stage it records as it goes. A stage
//! is its `repr(u32)` number; its words are those of cpu_stage_text.rs, so this file
//! holds no string value and extracts whole.

/// Points on the path of a CPU, in the order it passes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Stage {
    Unstarted = 0,
    ApEntered = 1,
    LapicArmed = 2,
    Online = 3,
    /// Past `sti`. Separates a CPU that never enabled interrupts from one that
    /// enabled them and still receives none, which are different faults.
    InterruptsOn = 10,
    /// Past the LAPIC readback, which takes the serial lock.
    Reported = 11,
    IdleLoop = 4,
    IdleCheckingQueue = 5,
    EnteringScheduler = 6,
    InScheduler = 7,
    SchedulerIdle = 8,
}

impl Stage {
    pub const fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::ApEntered,
            2 => Self::LapicArmed,
            3 => Self::Online,
            10 => Self::InterruptsOn,
            11 => Self::Reported,
            4 => Self::IdleLoop,
            5 => Self::IdleCheckingQueue,
            6 => Self::EnteringScheduler,
            7 => Self::InScheduler,
            8 => Self::SchedulerIdle,
            _ => Self::Unstarted,
        }
    }
}
