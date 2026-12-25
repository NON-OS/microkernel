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

//! What the browser keeps of where it has been, as the Privacy rows of its
//! Settings page say it, and what Clear all said once it emptied them: the
//! visits and page loads, the cookies each site keeps, the download list.
//! Bookmarks, settings and the files saved are the person's, and stay.

use alloc::format;
use alloc::string::String;

/// How much the browser keeps now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeptNow {
    /// Visits the History page lists.
    pub visits: usize,
    /// Sites with cookies kept, on every network.
    pub sites: usize,
    /// Downloads the Downloads page lists.
    pub downloads: usize,
}

impl KeptNow {
    /// Whether anything is kept that Clear all takes.
    pub fn any(self) -> bool {
        self.visits + self.sites + self.downloads > 0
    }
}

/// How much `shell` and the cookie jars keep now.
pub fn of(shell: &super::Shell) -> KeptNow {
    let mut sites = crate::browser::cookie::store::cookie_sites();
    sites.sort();
    sites.dedup();
    KeptNow { visits: shell.visits.len(), sites: sites.len(), downloads: shell.downloads.len() }
}

/// What the line under Clear all says it does before it is pressed:
/// site data is the cookies, kept records the visits and page loads.
pub const CLEARS: &str =
    "Clears site data, downloads list and kept records. Bookmarks and settings stay.";

/// What stays when Clear all is pressed.
pub const STAYS: &str = "Bookmarks, settings and saved files stay.";

/// The Privacy row's line: what the browser keeps now.
pub fn kept_line(k: KeptNow) -> String {
    if !k.any() {
        return String::from("Nothing kept from browsing");
    }
    format!("{}, {}, {} listed", visits(k.visits), sites(k.sites), downloads(k.downloads))
}

/// What Clear all says it cleared, `k` being what was kept before it.
pub fn cleared_words(k: KeptNow) -> String {
    if !k.any() {
        return format!("There was nothing to clear. {STAYS}");
    }
    format!(
        "Cleared {}, {} and {} from the list. {STAYS}",
        visits(k.visits),
        sites(k.sites),
        downloads(k.downloads)
    )
}

fn visits(n: usize) -> String {
    match n {
        1 => String::from("1 visit"),
        n => format!("{n} visits"),
    }
}

fn sites(n: usize) -> String {
    match n {
        1 => String::from("cookies of 1 site"),
        n => format!("cookies of {n} sites"),
    }
}

fn downloads(n: usize) -> String {
    match n {
        1 => String::from("1 download"),
        n => format!("{n} downloads"),
    }
}
