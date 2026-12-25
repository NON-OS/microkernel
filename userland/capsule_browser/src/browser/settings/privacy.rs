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

use nonos_app_skeleton::log_line::{say, Line};

use crate::browser::fetch::NetWire;
use crate::browser::shell::clear_kept::{clear_kept, forget_visits};
use crate::browser::shell::kept_now::{self, cleared_words};
use crate::browser::shell::settings_ui::{press, Press};
use crate::browser::shell::store;
use crate::browser::shell::types::DlState;
use crate::browser::shell::Shell;
use crate::browser::tabs::Tabs;
use crate::browser::ui::settings_geom::Control;

/// Clear history now, Clear download list and Remove all bookmarks. The
/// download list keeps a save still being written, which updates its own
/// record when it lands; the files on disk stay. Removing the bookmarks
/// takes a second click, and is saved so another window's merge does not
/// bring them back.
pub(super) fn clear(tabs: &mut Tabs, shell: &mut Shell, ctl: Control) {
    match ctl {
        Control::ClearAll => clear_all(tabs, shell),
        Control::ClearHistory => clear_history(tabs, shell),
        Control::ClearDownloads => shell.downloads.retain(|d| d.state == DlState::Saving),
        _ => match press(shell.settings.armed, shell.bookmarks.len()) {
            Press::Arm => shell.settings.armed = true,
            Press::Clear => {
                shell.settings.armed = false;
                shell.remove_all_bookmarks();
                store::sync(shell);
            }
            Press::Nothing => {}
        },
    }
}

/* Everything that says where this window has been goes: the visits the
 * History page lists, each tab's way back and forward (the page on screen
 * stays), the page loads about:loads keeps, the addresses remembered for
 * the hosts lately visited, and the connections each tab keeps open to
 * them. None of it was ever written to disk or sent anywhere. */
fn clear_history(tabs: &mut Tabs, shell: &mut Shell) {
    forget_tabs(tabs);
    forget_visits(shell);
    let _ = say(&Line::new(b"BROWSER").text(CLEARED.as_bytes()));
}

/* Clear all: history as Clear history now takes it, the cookies of every
 * site on every network, and the download list with each save still
 * waiting to be written (the files saved stay). Said on the status line,
 * over the page and on serial, by how much went: no site is named. */
fn clear_all(tabs: &mut Tabs, shell: &mut Shell) {
    let before = kept_now::of(shell);
    forget_tabs(tabs);
    clear_kept(shell);
    let said = cleared_words(before);
    let _ = say(&Line::new(b"BROWSER").text(said.as_bytes()));
    let state = tabs.active_mut();
    state.status = said.clone();
    state.ui.notice = Some((said, nonos_libc::mk_uptime_ms() + NOTICE_MS));
}

/* Each tab's way back and forward, the page on screen kept, and the
 * connections it keeps open to the hosts it went to. */
fn forget_tabs(tabs: &mut Tabs) {
    for tab in tabs.list.iter_mut() {
        tab.ui.history.keep_current();
        tab.pool.close_idle(&mut NetWire(tab.sockets_port));
    }
}

/* How long the words of Clear all stay over the page. */
const NOTICE_MS: i64 = 8_000;

/// What a screen reader is to be given once history is cleared.
pub const CLEARED: &str =
    "History cleared: visits, back and forward, page loads and remembered addresses";
