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

//! RTC update-ended interrupt control: enable and disable the Status B UIE
//! bit and report whether it is on.

use super::cmos::{cmos_read, cmos_write};
use super::constants::{status_b, Register};
use super::error::RtcResult;
use super::state::RTC_STATE;

pub fn enable_update_interrupt() -> RtcResult<()> {
    let status_b_val = cmos_read(Register::StatusB as u8);
    cmos_write(Register::StatusB as u8, status_b_val | status_b::UIE);

    let mut state = RTC_STATE.write();
    state.update_enabled = true;

    Ok(())
}

pub fn disable_update_interrupt() {
    let status_b_val = cmos_read(Register::StatusB as u8);
    cmos_write(Register::StatusB as u8, status_b_val & !status_b::UIE);

    let mut state = RTC_STATE.write();
    state.update_enabled = false;
}

pub fn is_update_interrupt_enabled() -> bool {
    RTC_STATE.read().update_enabled
}
