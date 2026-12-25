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

//! What each site keeps across every tab and the window, gathered for the
//! Site data page (shell/site_data.rs) from the same places a forget of a
//! site clears (event/forget_site.rs).

use alloc::string::String;
use alloc::vec::Vec;

use crate::browser::cookie::site::site;
use crate::browser::cookie::store::cookie_sites;
use crate::browser::fetch::load_log;
use crate::browser::net::remembered_hosts;
use crate::browser::shell::site_data::{tally, Kept, SiteKeeps};
use crate::browser::shell::{Page, Shell};
use crate::browser::tabs::Tabs;

/// What each site keeps now.
pub fn site_keeps(tabs: &Tabs, shell: &Shell) -> Vec<SiteKeeps> {
    let mut items: Vec<(String, Kept)> = Vec::new();
    items.extend(cookie_sites().into_iter().map(|s| (s, Kept::Cookie)));
    items.extend(shell.visits.iter().map(|v| (site(&v.host), Kept::Visit)));
    for tab in &tabs.list {
        let h = &tab.ui.history;
        let besides = h.entries.iter().enumerate().filter(|&(i, _)| i != h.index);
        items.extend(besides.map(|(_, url)| (site(&host_of(url)), Kept::Page)));
        items.extend(tab.pool.idle.iter().map(|i| (site(&i.host), Kept::Connection)));
    }
    items.extend(remembered_hosts().iter().map(|h| (site(h), Kept::Address)));
    let lines = load_log::lines();
    items
        .extend(lines.iter().filter_map(|l| load_log::line_host(l)).map(|h| (site(h), Kept::Load)));
    tally(items)
}

fn host_of(url: &str) -> String {
    crate::browser::url::parse(url).map(|u| u.host).unwrap_or_default()
}

impl super::Browser {
    /* What each site keeps, gathered while the Site data page is on show,
     * so it lists what is kept now and its rows press what they show. */
    pub(super) fn gather_sites(&mut self) {
        if self.shell.page == Page::Sites {
            self.shell.sites = site_keeps(&self.tabs, &self.shell);
        }
    }
}
