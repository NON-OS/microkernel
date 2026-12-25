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

//! SameSite. A cookie set without the attribute is Lax; Strict is kept;
//! None is taken only with Secure, and is Lax without it. A request made
//! from another site carries no Strict cookie, and no Lax one unless it is
//! a navigation of the whole tab by GET; what a page pulls in from another
//! site carries none at all (third_party_tests). A navigation the reader
//! starts from the browser itself is of the site it goes to, and once a
//! hop of one is made from another site, every later hop of it is too.

use std::fs;
use std::path::Path;

use super::fetch_fixtures::url_of;
use super::fetch_wire::FakeWire;
use crate::browser::cookie::jar::Jar;
use crate::browser::cookie::parse::{parse, Origin};
use crate::browser::cookie::store::{absorb, nav_reach};
use crate::browser::cookie::types::SameSite;
use crate::browser::cookie::Reach;
use crate::browser::fetch::open::open;
use crate::browser::fetch::run::run;
use crate::browser::fetch::types::Phase;
use crate::browser::net::mixnet::{Network, Way};

const NOW: i64 = 1_791_028_800;

fn kind(line: &str) -> Option<SameSite> {
    let at = Origin { host: "shop.example", path: "/", secure: true };
    parse(line, &at, NOW, false).map(|c| c.same_site)
}

#[test]
fn without_the_attribute_a_cookie_is_lax() {
    assert_eq!(kind("a=1"), Some(SameSite::Lax));
    assert_eq!(kind("a=1; Secure; HttpOnly"), Some(SameSite::Lax));
}

#[test]
fn strict_and_lax_are_kept_in_any_case() {
    assert_eq!(kind("a=1; SameSite=Strict"), Some(SameSite::Strict));
    assert_eq!(kind("a=1; samesite=STRICT"), Some(SameSite::Strict));
    assert_eq!(kind("a=1; SameSite = strict"), Some(SameSite::Strict));
    assert_eq!(kind("a=1; SameSite=Lax"), Some(SameSite::Lax));
}

#[test]
fn none_is_taken_only_with_secure() {
    assert_eq!(kind("a=1; SameSite=None; Secure"), Some(SameSite::None));
    assert_eq!(kind("a=1; Secure; SameSite=none"), Some(SameSite::None));
    assert_eq!(kind("a=1; SameSite=None"), Some(SameSite::Lax), "without Secure it is Lax");
}

#[test]
fn a_value_it_does_not_know_is_lax() {
    for v in ["", "Nonee", "strictly", "1", "None,Strict"] {
        assert_eq!(kind(&format!("a=1; SameSite={v}; Secure")), Some(SameSite::Lax), "{v:?}");
    }
    assert_eq!(kind("a=1; SameSite"), Some(SameSite::Lax));
}

#[test]
fn which_request_carries_which_kind() {
    use Reach::{Cross, CrossGet, Same};
    use SameSite::{Lax, None, Strict};
    for (kind, reach, sent) in [
        (Strict, Same, true),
        (Strict, CrossGet, false),
        (Strict, Cross, false),
        (Lax, Same, true),
        (Lax, CrossGet, true),
        (Lax, Cross, false),
        (None, Same, true),
        (None, CrossGet, true),
        (None, Cross, true),
    ] {
        assert_eq!(kind.sent(reach), sent, "{kind:?} {reach:?}");
    }
}

fn jar() -> Jar {
    let mut jar = Jar::new();
    let at = Origin { host: "shop.example", path: "/", secure: true };
    for line in ["s=1; SameSite=Strict", "l=1; SameSite=Lax", "d=1", "n=1; SameSite=None; Secure"] {
        assert!(jar.set(parse(line, &at, NOW, false).unwrap(), true, false, NOW), "{line}");
    }
    jar
}

#[test]
fn the_jar_holds_back_what_samesite_says() {
    let jar = jar();
    let sent = |reach| jar.header_from("shop.example", "/", true, false, reach, NOW);
    assert_eq!(sent(Reach::Same), "s=1; l=1; d=1; n=1");
    assert_eq!(sent(Reach::CrossGet), "l=1; d=1; n=1", "a cross-site GET of the tab: Lax");
    assert_eq!(sent(Reach::Cross), "n=1", "any other cross-site request: None only");
    assert_eq!(jar.header("shop.example", "/", true, false, NOW), sent(Reach::Same));
    assert_eq!(jar.header("shop.example", "/", true, true, NOW), sent(Reach::Same), "a script");
}

#[test]
fn where_a_navigation_is_made_from() {
    let to = url_of("https://www.shop.example/cart");
    assert_eq!(nav_reach(None, false, &to, false), Reach::Same, "the reader's");
    assert_eq!(nav_reach(None, false, &to, true), Reach::Same, "the reader's, a POST");
    assert_eq!(nav_reach(Some("shop.example"), false, &to, false), Reach::Same, "its own site");
    assert_eq!(nav_reach(Some("shop.example"), false, &to, true), Reach::Same);
    assert_eq!(nav_reach(Some("other.example"), false, &to, false), Reach::CrossGet);
    assert_eq!(nav_reach(Some("other.example"), false, &to, true), Reach::Cross, "a POST");
    assert_eq!(nav_reach(Some("example"), false, &to, false), Reach::CrossGet, "a suffix");
    assert_eq!(nav_reach(None, true, &to, false), Reach::CrossGet, "a hop after a cross one");
    assert_eq!(nav_reach(Some("shop.example"), true, &to, true), Reach::Cross);
}

/* The request a navigation fetch made from `reach` sends to `target`. */
fn sent_from(reach: Reach, target: &str) -> String {
    let mut w = FakeWire::at(0);
    let mut f = open(&mut w, url_of(target), None).expect("open");
    f.reach = reach;
    f.way = Way::Direct;
    run(&mut w, &mut f, 30);
    w.writable = true;
    run(&mut w, &mut f, 30);
    assert_eq!(f.phase, Phase::ReadBody);
    String::from_utf8_lossy(&w.sent_on(f.handle)).into_owned()
}

#[test]
fn a_navigation_from_another_site_carries_lax_and_never_strict() {
    let page = url_of("http://10.77.5.1:8000/");
    let set = "HTTP/1.1 200 OK\r\nSet-Cookie: st=1; SameSite=Strict\r\n\
               Set-Cookie: dl=1\r\n\r\n";
    absorb(Network::Direct, &page, set.as_bytes(), NOW);
    let same = sent_from(Reach::Same, "http://10.77.5.1:8000/");
    assert!(same.contains("\r\nCookie: st=1; dl=1\r\n"), "{same}");
    let get = sent_from(Reach::CrossGet, "http://10.77.5.1:8000/");
    assert!(get.contains("\r\nCookie: dl=1\r\n"), "{get}");
    let post = sent_from(Reach::Cross, "http://10.77.5.1:8000/");
    assert!(!post.contains("Cookie:"), "{post}");
    let unjudged = {
        let mut w = FakeWire::at(0);
        open(&mut w, url_of("http://10.77.5.1:8000/"), None).expect("open").reach
    };
    assert_eq!(unjudged, Reach::Cross, "a fetch nobody judged carries the fewest");
}

fn source(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_browser/src/browser");
    fs::read_to_string(root.join(rel)).expect(rel)
}

#[test]
fn every_navigation_says_who_started_it() {
    let load = source("fetch/nav/load.rs");
    assert!(load.contains("let reach = nav_reach(&state.nav_from, &url, post.is_some());"));
    assert!(load.contains("if reach != Reach::Same {\n        state.nav_from = NavFrom::Crossed;"));
    assert!(load.contains("reuse(&mut w, idle, url.clone(), Some(reach), Dest::Document)"));
    assert!(load.contains("f.reach = reach;"));
    let navigate = source("event/navigate.rs");
    assert!(
        navigate.contains("state.pending_nav = Some(url);\n    state.nav_from = NavFrom::Reader;")
    );
    /* What a page starts says it was the page's. */
    let page = "NavFrom::page(state.base.as_ref())";
    assert!(source("event/follow_link.rs").contains(&format!("let from = {page};")));
    assert!(source("event/form_send.rs").contains(&format!("state.nav_from = {page};")));
    let script = source("event/script_nav.rs");
    assert!(script.contains(&format!("state.nav_from = {page};")));
    assert!(script.contains(&format!("let from = {page};")), "history.back() from a script");
    assert!(source("fetch/nav/relaunch_nav.rs").contains("next.reach = job.reach;"));
    let request = source("fetch/plain/request.rs");
    assert!(request.contains("request_header(f.net(), &f.url, f.reach, now)"));
    let new = source("fetch/types/fetch_new.rs");
    assert!(new.contains("reach: crate::browser::cookie::Reach::Cross,"));
}
