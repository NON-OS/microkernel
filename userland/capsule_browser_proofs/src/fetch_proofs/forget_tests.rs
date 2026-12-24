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

//! Forgetting a site, on Ctrl+Shift+Delete: its cookies go from every
//! network's jar and its kept connections close, and nothing of any other
//! site is touched. The words say which site and how much went.

use std::fs;
use std::path::Path;

use nonos_app_skeleton::{KEY_DELETE, MOD_ALT, MOD_CTRL, MOD_SHIFT};

use super::fetch_fixtures::url_of;
use super::fetch_wire::FakeWire;
use crate::browser::cookie::store::{absorb, forget_site, forgot_words, request_header};
use crate::browser::fetch::pool::{Idle, Pool};
use crate::browser::net::mixnet::{Network, Way};
use crate::browser::ui::toolbar_key::{forget_key, toolbar_part};

const NOW: i64 = 1_791_028_800;
const NETS: [Network; 3] = [Network::Direct, Network::Nym, Network::Tor];

fn set(lines: &[&str]) -> String {
    let mut raw = String::from("HTTP/1.1 200 OK\r\n");
    for l in lines {
        raw.push_str(&format!("Set-Cookie: {l}\r\n"));
    }
    raw + "\r\n"
}

fn sent(net: Network, target: &str) -> String {
    request_header(net, &url_of(target), NOW).unwrap_or_default()
}

#[test]
fn the_sites_cookies_go_on_every_network_and_no_other_sites() {
    let shop = url_of("https://www.forget-shop.example/");
    let cdn = url_of("https://cdn.forget-shop.example/");
    let other = url_of("https://forget-other.example/");
    let alike = url_of("https://forget-shop.example.evil.test/");
    for net in NETS {
        absorb(
            net,
            &shop,
            set(&["a=1; Path=/", "b=2; Domain=forget-shop.example"]).as_bytes(),
            NOW,
        );
        absorb(net, &cdn, set(&["c=3; Path=/"]).as_bytes(), NOW);
        absorb(net, &other, set(&["keep=1; Path=/"]).as_bytes(), NOW);
        absorb(net, &alike, set(&["alike=1; Path=/"]).as_bytes(), NOW);
    }
    let (site, gone) = forget_site("cdn.forget-shop.example");
    assert_eq!((site.as_str(), gone), ("forget-shop.example", 9), "three cookies on three jars");
    for net in NETS {
        assert_eq!(sent(net, "https://www.forget-shop.example/"), "", "{net:?}");
        assert_eq!(sent(net, "https://cdn.forget-shop.example/"), "", "{net:?}");
        assert_eq!(sent(net, "https://forget-other.example/"), "keep=1", "{net:?}");
        assert_eq!(sent(net, "https://forget-shop.example.evil.test/"), "alike=1", "{net:?}");
    }
    assert_eq!(forget_site("www.forget-shop.example").1, 0, "a second forget finds nothing");
}

#[test]
fn a_cookie_set_again_after_forgetting_is_new() {
    let at = url_of("https://forget-again.example/");
    absorb(Network::Nym, &at, set(&["sid=old; Path=/"]).as_bytes(), NOW);
    forget_site("forget-again.example");
    absorb(Network::Nym, &at, set(&["sid=new; Path=/"]).as_bytes(), NOW);
    assert_eq!(sent(Network::Nym, "https://forget-again.example/"), "sid=new");
}

fn idle(host: &str, handle: u32) -> Idle {
    Idle {
        host: String::from(host),
        port: 443,
        https: true,
        handle,
        tls: None,
        buf: Vec::new(),
        consumed: 0,
        tx_seq: 0,
        used: 1,
        since_ms: 0,
        way: Way::Direct,
    }
}

#[test]
fn only_the_sites_kept_connections_close() {
    let mut w = FakeWire::at(0);
    let mut pool = Pool::new();
    for (i, host) in ["www.kept-shop.example", "cdn.kept-shop.example", "kept-other.example"]
        .into_iter()
        .enumerate()
    {
        pool.idle.push(idle(host, 70 + i as u32));
    }
    assert_eq!(pool.close_site(&mut w, "kept-shop.example"), 2);
    assert_eq!(w.closed, [70, 71]);
    let left: Vec<&str> = pool.idle.iter().map(|i| i.host.as_str()).collect();
    assert_eq!(left, ["kept-other.example"]);
}

#[test]
fn the_words_name_the_site_and_how_much_went() {
    assert_eq!(forgot_words("shop.example", 0), "Forgot shop.example: it had no cookies kept");
    assert_eq!(forgot_words("shop.example", 1), "Forgot shop.example: 1 cookie removed");
    assert_eq!(forgot_words("shop.example", 9), "Forgot shop.example: 9 cookies removed");
}

#[test]
fn ctrl_shift_delete_and_nothing_else_forgets() {
    assert!(forget_key(KEY_DELETE, MOD_CTRL | MOD_SHIFT));
    for flags in [0, MOD_CTRL, MOD_SHIFT, MOD_CTRL | MOD_SHIFT | MOD_ALT, MOD_ALT] {
        assert!(!forget_key(KEY_DELETE, flags), "{flags:#x}");
    }
    assert!(!forget_key(u32::from(b'd'), MOD_CTRL | MOD_SHIFT));
    assert_eq!(toolbar_part(KEY_DELETE, MOD_CTRL | MOD_SHIFT), None, "no button shares it");
}

fn source(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_browser/src/browser");
    fs::read_to_string(root.join(rel)).expect(rel)
}

#[test]
fn the_key_is_taken_wherever_the_keyboard_is_and_said_three_ways() {
    let keys = source("event/toolbar_keys.rs");
    let at = keys.find("forget_key(event.code, event.flags)").expect("the key is read");
    assert!(at < keys.find("toolbar_part(event.code").expect("toolbar"), "before the toolbar");
    let route = source("app/route.rs");
    assert!(route.find("toolbar_key(").expect("routed") < route.find("on_event(").expect("page"));
    let forget = source("event/forget_site.rs");
    for said in ["say(&Line::new(b\"BROWSER\")", "state.status = line", "state.ui.notice = Some"] {
        assert!(forget.contains(said), "{said}");
    }
    assert!(forget.contains("close_site(&mut NetWire"), "the kept connections close");
}
