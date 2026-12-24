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

//! Third-party cookies are off. What a page pulls in from another site
//! carries no cookie and keeps none it sets, so a site embedded across
//! many pages cannot follow the reader from one to the next; the page's
//! own site, any of its hosts, still carries and keeps its own.

use std::fs;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use super::fetch_fixtures::url_of;
use super::fetch_wire::FakeWire;
use crate::browser::cookie::site::site;
use crate::browser::cookie::store::{absorb, first_party, set_page_site, swap_page_site};
use crate::browser::fetch::pool::Pool;
use crate::browser::http::request::Dest;
use crate::browser::net::mixnet::Network;

const NOW: i64 = 1_791_028_800;

/* The page on screen is one process global; the tests that set it take
 * turns. */
static PAGE: Mutex<()> = Mutex::new(());

pub(super) fn page_at(host: &str) -> MutexGuard<'static, ()> {
    let held = PAGE.lock().unwrap_or_else(|e| e.into_inner());
    set_page_site(host);
    held
}

fn set(v: &str) -> String {
    format!("HTTP/1.1 200 OK\r\nSet-Cookie: {v}; Path=/\r\n\r\n")
}

/// The request bytes a page's fetch of `target` sends over Nym, once the
/// proxy has opened the stream, and whether it was judged first party.
fn pulled_in(target: &str) -> (Vec<u8>, bool) {
    let mut w = FakeWire::at(0);
    w.mixnet = true;
    w.writable = true;
    let mut pool = Pool::new();
    let f = pool.start(&mut w, url_of(target), None, Dest::Document).expect("start");
    let (handle, cookies) = (f.handle, f.cookies);
    pool.step(&mut w, 30);
    w.deliver(handle, &[5, 0]);
    pool.step(&mut w, 30);
    w.deliver(handle, &[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
    pool.step(&mut w, 30);
    let sent = w.sent.iter().filter(|(h, _)| *h == handle).flat_map(|(_, b)| b.clone());
    (sent.collect(), cookies)
}

fn carries_cookie(sent: &[u8]) -> bool {
    sent.windows(9).any(|w| w == b"\r\nCookie:")
}

#[test]
fn a_site_is_the_label_above_its_public_suffix() {
    assert_eq!(site("cdn.shop.example.com"), "example.com");
    assert_eq!(site("WWW.Example.COM."), "example.com");
    assert_eq!(site("shop.co.uk"), "shop.co.uk");
    assert_eq!(site("a.b.shop.co.uk"), "shop.co.uk");
    assert_eq!(site("co.uk"), "co.uk", "a public suffix is its own site");
    assert_eq!(site("cdn.abcdef.onion"), "abcdef.onion");
    assert_eq!(site("10.0.2.2"), "10.0.2.2", "an address is its own site");
    assert_ne!(site("a.github.io"), site("b.github.io"), "a private suffix splits sites");
}

#[test]
fn a_tracker_on_another_site_carries_no_cookie() {
    let tracker = url_of("http://ads.tracker-elsewhere.example/pixel.gif");
    absorb(Network::Nym, &tracker, set("uid=42").as_bytes(), NOW);
    let _page = page_at("news.reader-site.example");
    assert!(!first_party(&tracker));
    let (sent, cookies) = pulled_in("http://ads.tracker-elsewhere.example/pixel.gif");
    assert!(!cookies, "the fetch is marked third party");
    assert!(!sent.is_empty() && !carries_cookie(&sent), "{}", String::from_utf8_lossy(&sent));
}

#[test]
fn the_pages_own_site_still_carries_its_cookie() {
    let cdn = url_of("http://cdn.own-site.example/a.css");
    absorb(Network::Nym, &cdn, set("own=1").as_bytes(), NOW);
    let _page = page_at("www.own-site.example");
    assert!(first_party(&cdn), "another host of the page's site is first party");
    let (sent, cookies) = pulled_in("http://cdn.own-site.example/a.css");
    assert!(cookies);
    let line = b"\r\nCookie: own=1\r\n";
    assert!(sent.windows(line.len()).any(|w| w == line), "{}", String::from_utf8_lossy(&sent));
}

#[test]
fn before_any_page_nothing_pulled_in_is_first_party() {
    let _page = page_at("");
    assert!(!first_party(&url_of("http://any-site.example/")));
}

#[test]
fn a_tab_out_of_view_keeps_its_own_site() {
    let _page = page_at("front.example");
    /* What tab_scope::swap does with a background tab's site, both ways. */
    let mut back = String::from("back.example");
    swap_page_site(&mut back);
    assert!(first_party(&url_of("http://cdn.back.example/")));
    assert!(!first_party(&url_of("http://cdn.front.example/")));
    swap_page_site(&mut back);
    assert_eq!(back, "back.example", "the background tab keeps its own");
    assert!(first_party(&url_of("http://cdn.front.example/")), "the tab in view's again");
}

fn source(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_browser/src/browser");
    fs::read_to_string(root.join(rel)).expect(rel)
}

#[test]
fn a_third_party_response_keeps_nothing_and_a_page_sets_its_site() {
    let respond = source("fetch/land/respond.rs");
    assert!(respond.contains("raw.as_deref().filter(|_| job.cookies)"), "absorb is gated");
    let commit = source("fetch/nav/commit_nav.rs");
    assert!(commit.contains("set_page_site(&job.url.host)"));
    let start = source("fetch/pool/start.rs");
    assert!(start.contains("fetch.cookies = cookies;"), "every pooled fetch is judged");
    let scope = source("tab_scope.rs");
    assert!(scope.contains("swap_page_site(&mut scope.site);"), "a background tab's site");
}
