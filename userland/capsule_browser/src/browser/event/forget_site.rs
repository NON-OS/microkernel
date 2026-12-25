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

use crate::browser::cookie::site::site;
use crate::browser::cookie::store::{forget_site, forgot_words};
use crate::browser::fetch::{load_log, NetWire};
use crate::browser::net::forget_addresses_of;
use crate::browser::omnibox::Change;
use crate::browser::shell::Shell;
use crate::browser::tabs::Tabs;

/// How long the notice stays over the page.
const NOTICE_MS: i64 = 6_000;

/* Everything the window kept of the site goes, in every tab: its cookies
 * from every network's jar, the connections kept open to it, its visits
 * on the History page, its pages in each tab's way back and forward (the
 * page on screen stays), its page loads in about:loads, and the addresses
 * remembered for its hosts. So the next visit starts from nothing kept.
 * Bookmarks and saved downloads, which the person chose to keep, stay, and
 * nothing of any other site is touched. The words go on the status line,
 * in the notice over the page and on serial, which is what a screen reader
 * is to be given. */
pub fn forget(tabs: &mut Tabs, shell: &mut Shell) {
    let host = tabs.active().base.as_ref().map(|url| url.host.clone());
    match host {
        Some(host) if !host.is_empty() => forget_named(tabs, shell, &host),
        _ => tell(tabs, String::from("No site is open, so nothing was forgotten")),
    }
}

/// Forget everything kept of the site `host` belongs to, as `forget` does,
/// from the page in view or a row of the Site data page.
pub fn forget_named(tabs: &mut Tabs, shell: &mut Shell, host: &str) {
    let (gone_site, gone) = forget_site(host);
    forget_kept(tabs, shell, &gone_site);
    tell(tabs, forgot_words(&gone_site, gone));
}

/* The words of a forget, on the status line and over the page; the serial
 * line has the site put as "a site". */
fn tell(tabs: &mut Tabs, line: String) {
    /* The serial line says what was forgotten, not of which site. */
    let _ = say(&Line::new(b"BROWSER").text(load_log::unnamed(&line).as_bytes()));
    let state = tabs.active_mut();
    state.status = line.clone();
    state.ui.notice = Some((line, nonos_libc::mk_uptime_ms() + NOTICE_MS));
    state.mark(Change::Bubble);
}

/// Forget what every tab and the window kept of `gone_site`, its cookies
/// apart.
pub fn forget_kept(tabs: &mut Tabs, shell: &mut Shell, gone_site: &str) {
    let of_site = |host: &str| site(host) == gone_site;
    let url_of_site = |url: &str| crate::browser::url::parse(url).is_some_and(|u| of_site(&u.host));
    for tab in tabs.list.iter_mut() {
        tab.pool.close_site(&mut NetWire(tab.sockets_port), gone_site);
        tab.ui.history.forget_where(url_of_site);
    }
    shell.visits.retain(|v| !of_site(&v.host));
    load_log::forget_hosts(of_site);
    forget_addresses_of(of_site);
}
