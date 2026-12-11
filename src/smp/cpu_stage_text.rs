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

//! The words of a stage, for the shootdown report that prints where a CPU stopped.

use super::cpu_stage::Stage;

impl Stage {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unstarted => "unstarted",
            Self::ApEntered => "ap-entered",
            Self::LapicArmed => "lapic-armed",
            Self::Online => "online",
            Self::InterruptsOn => "interrupts-on",
            Self::Reported => "reported",
            Self::IdleLoop => "idle-loop",
            Self::IdleCheckingQueue => "idle-checking-queue",
            Self::EnteringScheduler => "entering-scheduler",
            Self::InScheduler => "in-scheduler",
            Self::SchedulerIdle => "scheduler-idle",
        }
    }
}
