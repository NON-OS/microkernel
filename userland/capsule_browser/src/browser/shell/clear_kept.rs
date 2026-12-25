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

//! What Clear history and Clear all take of the window, apart from each
//! tab's way back and its open connections: the visits, the page loads
//! about:loads keeps and the addresses remembered for the hosts visited;
//! and for Clear all, every site's cookies on every network and the
//! download list, a save still being written keeping its row. Bookmarks,
//! settings and the files saved stay; none of the rest was written to
//! disk.

use crate::browser::cookie::store::{cookie_sites, forget_site};
use crate::browser::fetch::load_log;
use crate::browser::net::forget_addresses;

use super::types::DlState;
use super::Shell;

/// History, as Clear history now takes it from the window.
pub fn forget_visits(shell: &mut Shell) {
    shell.visits.clear();
    load_log::clear();
    forget_addresses();
}

/// Everything Clear all takes from the window.
pub fn clear_kept(shell: &mut Shell) {
    forget_visits(shell);
    let mut sites = cookie_sites();
    sites.sort();
    sites.dedup();
    for site in &sites {
        forget_site(site);
    }
    shell.downloads.retain(|d| d.state == DlState::Saving);
}
