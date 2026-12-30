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
//! The notice of the router that it gave up keys: held while the focus was
//! not known, or pressed for a process that refused the send or takes no
//! keys (capsule_input_router route/focus_hold.rs): said on the debug log
//! with how many and how many in all, never which key or when, at the
//! first, the eighth and the sixty-fourth notice. The router writes no log
//! of its own. Which frame is the notice: state/router_notice.rs.

use core::sync::atomic::{AtomicU32, Ordering};

use nonos_app_skeleton::log_line::{say as log, Line};

use crate::state::router_notice::{keys_given_up, keys_said_at};

static NOTICES: AtomicU32 = AtomicU32::new(0);

pub fn say(frame: &[u8]) {
    let n = NOTICES.fetch_add(1, Ordering::Relaxed).saturating_add(1);
    if !keys_said_at(n) {
        return;
    }
    let (now, total) = keys_given_up(frame);
    let why = b"keys given up by the router, the focus not known or the send refused: ";
    let line = Line::new(b"SHELL").text(why);
    let _ = log(&line.num(now.into()).text(b" now, ").num(total.into()).text(b" in all"));
}
