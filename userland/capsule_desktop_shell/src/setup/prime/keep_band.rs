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

//! The band the dock keeps at the foot of the screen, told to the window
//! manager once the dock's window is open, so new windows open clear of it
//! and apps size their first window above it. Tried as the window is.

use nonos_libc::mk_idle_ms;

use super::open_chrome_windows::{OPEN_RETRIES, REST_MS};
use crate::render::layout::FOOT_BAND_LOGICAL;
use crate::state::Context;
use crate::wm_client;

pub(super) fn keep_band(ctx: &mut Context) -> Result<(), &'static str> {
    for attempt in 0..OPEN_RETRIES {
        let rid = ctx.issue_request_id();
        if wm_client::bottom_band_set(ctx.ports.wm_port, rid, FOOT_BAND_LOGICAL).is_ok() {
            return Ok(());
        }
        if attempt + 1 < OPEN_RETRIES {
            mk_idle_ms(REST_MS);
        }
    }
    Err("wm rejected the dock's bottom band")
}
