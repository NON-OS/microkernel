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

//! Re-exports the LAPIC timer API: mask and unmask, calibration, divider
//! codes, `TimerMode`, and enable, one-shot, deadline and current count.

pub use super::timer_mask::{timer_mask, timer_unmask};
pub use super::timer_mode::{calibrate_timer, divider_to_code, TimerMode};
pub use super::timer_ops::{timer_current, timer_deadline_tsc, timer_enable, timer_oneshot};
