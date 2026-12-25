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
//! network's jar, and in every tab its kept connections close and its
//! pages leave the way back and forward (the page on screen stays); its
//! visits, page loads and remembered addresses go from the window. Nothing
//! of any other site is touched. The words say which site and how much went.

use std::fs;
use std::path::Path;

use nonos_app_skeleton::{KEY_DELETE, MOD_ALT, MOD_CTRL, MOD_SHIFT};

use super::fetch_fixtures::url_of;
use super::fetch_wire::FakeWire;
use crate::browser::cookie::store::{absorb, forget_site, forgot_words, request_header};
use crate::browser::cookie::Reach;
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
    request_header(net, &url_of(target), Reach::Same, NOW).unwrap_or_default()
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
    let route = source("app/route.rs");
    let at = route.find("forget_key(event.code, event.flags)").expect("the key is read");
    assert!(at < route.find("toolbar_key(").expect("toolbar"), "before the toolbar");
    assert!(route.contains("forget(&mut self.tabs, &mut self.shell);"), "across every tab");
    assert!(route.find("toolbar_key(").expect("routed") < route.find("on_event(").expect("page"));
    let forget = source("event/forget_site.rs");
    for said in ["say(&Line::new(b\"BROWSER\")", "state.status = line", "state.ui.notice = Some"] {
        assert!(forget.contains(said), "{said}");
    }
    assert!(forget.contains("close_site(&mut NetWire"), "the kept connections close");
}

fn history(urls: &[&str], at: usize) -> crate::browser::omnibox::History {
    let mut h = crate::browser::omnibox::History::new();
    h.entries = urls.iter().map(|u| String::from(*u)).collect();
    h.index = at;
    h
}

#[test]
fn a_tabs_way_back_and_forward_loses_the_site_but_the_page_on_screen() {
    let gone = |u: &str| u.contains("shop.example");
    let mut h =
        history(&["https://shop.example/a", "https://other.example/", "https://shop.example/b"], 2);
    h.forget_where(gone);
    assert_eq!(
        (h.entries.clone(), h.index),
        (vec!["https://other.example/".to_string(), "https://shop.example/b".to_string()], 1)
    );
    let mut h =
        history(&["https://shop.example/a", "https://other.example/", "https://shop.example/b"], 0);
    h.forget_where(gone);
    assert_eq!(
        (h.entries.clone(), h.index),
        (vec!["https://shop.example/a".to_string(), "https://other.example/".to_string()], 0)
    );
    let mut h = history(&["https://x.example/", "https://other.example/", "https://y.example/"], 1);
    h.forget_where(|u: &str| !u.contains("other"));
    assert_eq!((h.current(), h.entries.len(), h.index), (Some("https://other.example/"), 1, 0));
}

#[test]
fn a_load_line_is_of_the_host_it_names() {
    use crate::browser::fetch::load_log::line_host;
    assert_eq!(
        line_host("[BROWSER] www.shop.example: page after 1 s, 4 KB in, over Tor"),
        Some("www.shop.example")
    );
    assert_eq!(line_host("not a load line"), None);
}

#[test]
fn the_sites_page_loads_go_and_no_other_sites() {
    use crate::browser::fetch::load_log;
    load_log::clear();
    for host in ["www.loads-site.example", "loads-else.example", "cdn.loads-site.example"] {
        load_log::keep(&format!("[BROWSER] {host}: page after 1 s, 4 KB in, over Tor"));
    }
    load_log::forget_hosts(|h| h.ends_with("loads-site.example"));
    assert_eq!(
        load_log::lines(),
        ["[BROWSER] loads-else.example: page after 1 s, 4 KB in, over Tor"]
    );
    load_log::clear();
}

/* Everything the window kept of the site goes, in every tab and from the
 * window, by the site of each host: what it kept of any other site stays. */
#[test]
fn forgetting_a_site_takes_what_every_tab_and_the_window_kept_of_it() {
    let forget = source("event/forget_site.rs");
    let at = forget.find("pub fn forget_kept").expect("forget_kept");
    let body = &forget[at..];
    assert!(body.contains("let of_site = |host: &str| site(host) == gone_site;"), "by the site");
    assert!(body.contains("for tab in tabs.list.iter_mut() {"), "every tab, not the one in view");
    for step in [
        "tab.pool.close_site(&mut NetWire(tab.sockets_port), gone_site);",
        "tab.ui.history.forget_where(url_of_site);",
        "shell.visits.retain(|v| !of_site(&v.host));",
        "load_log::forget_hosts(of_site);",
        "forget_addresses_of(of_site);",
    ] {
        assert!(body.contains(step), "{step}");
    }
    let named = forget.find("pub fn forget_named(").expect("forget_named");
    let key = &forget[forget.find("pub fn forget(").expect("forget")..named];
    assert!(key.contains("forget_named(tabs, shell, &host)"), "the key forgets as a row does");
    let whole = &forget[named..at];
    let cookies = whole.find("forget_site(host)").expect("cookies");
    assert!(cookies < whole.find("forget_kept(tabs, shell, &gone_site)").expect("the rest"));
    for kept in ["bookmarks", "downloads"] {
        assert!(!body.contains(kept), "{kept} are the person's and stay");
    }
    let cache = source("net/resolve_cache.rs");
    assert!(cache.contains("pub fn forget_hosts(gone: impl Fn(&str) -> bool) {\n    NAMES.lock().retain(|(name, _, _)| !gone(name));\n}"));
}

/* The browser writes two files and no others: the window's kept settings
 * and a download the person saves. Each goes through vfs persist, which an
 * amnesic boot refuses, so on such a boot both stay in memory and go at
 * its end; everything else the browser keeps is in its own memory only. */
#[test]
fn only_two_files_are_written_and_each_through_the_persist_gate() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_browser/src");
    let mut writers = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).expect("dir") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = fs::read_to_string(&path).expect("read");
                if text.contains("vfs::write_file(") || text.contains("vfs::write_new(") {
                    let rel = path.strip_prefix(&root).expect("under src").display().to_string();
                    assert!(
                        text.contains("vfs::persist(pid,"),
                        "{rel}: written without the persist gate"
                    );
                    writers.push(rel);
                }
            }
        }
    }
    writers.sort();
    assert_eq!(writers, ["browser/shell/save_vfs.rs", "browser/shell/store/save.rs"]);
    assert!(source("shell/store/paths.rs")
        .contains("pub const STATE: &[u8] = b\"/home/.browser/state.bin\";"));
    assert!(source("shell/save_vfs.rs").contains("const DIR: &str = \"/home/Downloads\";"));
}
