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

//! What the Site data page counts of cookies (cookie/store.rs
//! `cookie_sites`): one entry a cookie, on every network's jar, each under
//! the site it belongs to, and none of a site once it is forgotten.

use super::fetch_fixtures::url_of;
use crate::browser::cookie::store::{absorb, cookie_sites, forget_site};
use crate::browser::net::mixnet::Network;
use crate::browser::shell::site_data::{tally, Kept};

const NOW: i64 = 1_791_028_800;

fn set(lines: &[&str]) -> String {
    let mut raw = String::from("HTTP/1.1 200 OK\r\n");
    for l in lines {
        raw.push_str(&format!("Set-Cookie: {l}\r\n"));
    }
    raw + "\r\n"
}

fn counted(site: &str) -> usize {
    let items = cookie_sites().into_iter().map(|s| (s, Kept::Cookie));
    tally(items).into_iter().find(|k| k.site == site).map_or(0, |k| k.cookies)
}

#[test]
fn every_cookie_is_counted_under_its_site_on_every_network() {
    let www = url_of("https://www.census-shop.example/");
    let cdn = url_of("https://cdn.census-shop.example/");
    absorb(Network::Direct, &www, set(&["a=1; Path=/", "b=2; Path=/"]).as_bytes(), NOW);
    absorb(Network::Nym, &cdn, set(&["c=3; Domain=census-shop.example"]).as_bytes(), NOW);
    absorb(Network::Tor, &url_of("https://census-other.example/"), set(&["d=4"]).as_bytes(), NOW);
    assert_eq!(counted("census-shop.example"), 3, "two on Direct and one on Nym");
    assert_eq!(counted("census-other.example"), 1);
    forget_site("www.census-shop.example");
    assert_eq!(counted("census-shop.example"), 0, "nothing is counted once forgotten");
    assert_eq!(counted("census-other.example"), 1, "another site keeps its own");
}
