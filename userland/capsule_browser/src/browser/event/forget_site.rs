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

//! Forgetting the site of the page in view, on Ctrl+Shift+Delete.

use alloc::string::String;

use nonos_app_skeleton::log_line::{say, Line};

use crate::browser::cookie::store::{forget_site, forgot_words};
use crate::browser::fetch::NetWire;
use crate::browser::omnibox::Change;
use crate::browser::state::State;

/// How long the notice stays over the page.
const NOTICE_MS: i64 = 6_000;

/* The site's cookies go from every network's jar, and its connections kept
 * in this tab close, so the next visit starts from nothing kept. Nothing of
 * any other site is touched. The words go on the status line, in the
 * notice over the page and on serial, which is what a screen reader is to
 * be given. */
pub(super) fn forget(state: &mut State) {
    let line = match state.base.as_ref().map(|url| url.host.clone()) {
        Some(host) if !host.is_empty() => {
            let (site, gone) = forget_site(&host);
            state.pool.close_site(&mut NetWire(state.sockets_port), &site);
            forgot_words(&site, gone)
        }
        _ => String::from("No site is open, so nothing was forgotten"),
    };
    let _ = say(&Line::new(b"BROWSER").text(line.as_bytes()));
    state.status = line.clone();
    state.ui.notice = Some((line, nonos_libc::mk_uptime_ms() + NOTICE_MS));
    state.mark(Change::Bubble);
}
