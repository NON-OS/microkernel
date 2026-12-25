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

//! What each site keeps in this window, as the Site data page lists it:
//! counted from everything a forget of the site clears
//! (event/forget_site.rs), and said in plain words. All of it is held in
//! memory and nothing of it is written anywhere, so it goes when the
//! Browser closes, on a boot that keeps files as on one that does not.

use alloc::string::String;
use alloc::vec::Vec;

/// One thing a site keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// A cookie, in any network's jar.
    Cookie,
    /// A visit on the History page.
    Visit,
    /// A page in a tab's way back or forward, the page on screen apart.
    Page,
    /// A connection kept open for the next request.
    Connection,
    /// An address remembered for one of its hosts.
    Address,
    /// A line of about:loads.
    Load,
}

/// What one site keeps, counted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SiteKeeps {
    pub site: String,
    pub cookies: usize,
    pub visits: usize,
    pub pages: usize,
    pub connections: usize,
    pub addresses: usize,
    pub loads: usize,
}

/// The title of the page and the line under it.
pub const TITLE: &str = "Site data";
pub const NOTE: &str = "Kept in memory only, and gone when the Browser closes";
/// What the page says with no site keeping anything.
pub const NONE_KEPT: &str =
    "No site keeps anything. Sites a page pulls in from elsewhere keep no cookies.";

/// Each site with what it keeps, sorted by its name; a site keeping
/// nothing is not listed, nor is anything with no site, such as a page of
/// the Browser's own.
pub fn tally(items: impl IntoIterator<Item = (String, Kept)>) -> Vec<SiteKeeps> {
    let mut out: Vec<SiteKeeps> = Vec::new();
    for (site, kept) in items {
        if site.is_empty() {
            continue;
        }
        let at = match out.binary_search_by(|k| k.site.as_str().cmp(site.as_str())) {
            Ok(i) => i,
            Err(i) => {
                out.insert(i, SiteKeeps { site, ..SiteKeeps::default() });
                i
            }
        };
        let k = &mut out[at];
        match kept {
            Kept::Cookie => k.cookies += 1,
            Kept::Visit => k.visits += 1,
            Kept::Page => k.pages += 1,
            Kept::Connection => k.connections += 1,
            Kept::Address => k.addresses += 1,
            Kept::Load => k.loads += 1,
        }
    }
    out
}

/// What `k` keeps, in words: each kind it keeps, counted, cookies first.
pub fn words(k: &SiteKeeps) -> String {
    let parts = [
        (k.cookies, "cookie", "cookies"),
        (k.visits, "visit in History", "visits in History"),
        (k.pages, "page in Back and Forward", "pages in Back and Forward"),
        (k.connections, "open connection", "open connections"),
        (k.addresses, "remembered address", "remembered addresses"),
        (k.loads, "line in about:loads", "lines in about:loads"),
    ];
    let said: Vec<String> = parts
        .iter()
        .filter(|(n, _, _)| *n > 0)
        .map(|&(n, one, many)| alloc::format!("{n} {}", if n == 1 { one } else { many }))
        .collect();
    said.join(", ")
}
