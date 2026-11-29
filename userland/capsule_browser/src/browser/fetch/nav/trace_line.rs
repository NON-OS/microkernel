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

//! One line of a navigation's progress on the serial console.

use crate::browser::fetch::net_wire::NetWire;
use crate::browser::fetch::types::Fetch;
use crate::browser::fetch::{load_log, nav_trace};
use crate::browser::net::Source;

/// The load's line on the serial console (`nav_trace`).
pub(super) fn trace(w: &mut NetWire, job: &Fetch, what: &str) {
    let line = nav_trace::line(job, w.now_ms(), what);
    load_log::note(w, &line);
}
