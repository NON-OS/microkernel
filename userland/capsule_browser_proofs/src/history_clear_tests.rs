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

//! Clear history now takes everything that says where the window has been,
//! and nothing of it was ever written to disk or sent anywhere: the visits,
//! each tab's way back and forward (the page on screen stays), the page
//! loads about:loads keeps, the addresses remembered for hosts lately
//! visited and the connections kept open to them.

use std::fs;
use std::path::Path;

use crate::browser::fetch::load_log;
use crate::browser::omnibox::History;

fn source(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_browser/src/browser");
    fs::read_to_string(root.join(rel)).expect(rel)
}

#[test]
fn back_and_forward_go_and_the_page_on_screen_stays() {
    let mut h = History::new();
    for url in ["https://a.example/", "https://b.example/", "https://c.example/"] {
        h.push(url);
    }
    h.index = 1;
    h.keep_current();
    assert_eq!(h.entries, ["https://b.example/"], "neither back nor forward is left");
    assert_eq!((h.index, h.current()), (0, Some("https://b.example/")));
    let mut empty = History::new();
    empty.keep_current();
    assert!(empty.entries.is_empty() && empty.current().is_none());
}

#[test]
fn the_page_loads_log_is_emptied() {
    load_log::keep("DONE https://visited.example/ in 120 ms over Nym");
    assert!(load_log::lines().iter().any(|l| l.contains("visited.example")));
    load_log::clear();
    assert!(!load_log::lines().iter().any(|l| l.contains("visited.example")));
    assert!(load_log::page().contains("No page has been loaded"));
}

#[test]
fn clearing_takes_every_kind_and_says_so() {
    let privacy = source("settings/privacy.rs");
    let at = privacy.find("fn clear_history").expect("clear_history");
    let body = &privacy[at..];
    for step in [
        "forget_tabs(tabs);\n    forget_visits(shell);",
        "tab.ui.history.keep_current()",
        "tab.pool.close_idle(",
        "say(&Line::new(b\"BROWSER\")",
    ] {
        assert!(body.contains(step), "{step}");
    }
    let kept = include_str!("../../capsule_browser/src/browser/shell/clear_kept.rs");
    let visits = &kept[kept.find("pub fn forget_visits(").expect("forget_visits")..];
    let visits = &visits[..visits.find("\n}\n").expect("end")];
    for step in ["shell.visits.clear()", "load_log::clear()", "forget_addresses()"] {
        assert!(visits.contains(step), "{step}");
    }
    assert!(body.contains("for tab in tabs.list.iter_mut()"), "every tab, not the one in view");
    let cache = source("net/resolve_cache.rs");
    assert!(cache.contains("pub fn forget_all() {\n    NAMES.lock().clear();\n}"));
}

#[test]
fn nothing_of_history_or_downloads_is_written_to_disk() {
    let codec = source("shell/store/codec.rs");
    let at = codec.find("pub struct Persisted {").expect("Persisted");
    let fields = &codec[at..at + codec[at..].find('}').expect("end")];
    let kept: Vec<&str> = fields
        .lines()
        .filter_map(|l| l.trim().strip_prefix("pub "))
        .filter_map(|l| l.split(':').next())
        .filter(|name| !name.starts_with("struct"))
        .collect();
    assert_eq!(kept, ["bookmarks", "groups", "reader", "appearance", "search"]);
}

#[test]
fn image_and_style_caches_hold_only_the_page_on_screen() {
    let teardown = source("fetch/nav/teardown.rs");
    assert!(teardown.contains("state.images.reset();"));
    /* The next page takes the user-agent sheet, which is the browser's
     * own, and nothing of the page left: no rule, style or layout of it. */
    assert!(
        teardown.contains("state.css_cache = state.css_cache.take().map(CssCache::for_next_page);")
    );
    let api = include_str!("../../capsule_browser/src/browser/css/cache/api.rs");
    let next = &api[api.find("pub fn for_next_page").expect("for_next_page")..];
    let next = &next[..next.find("\n    }\n").expect("end")];
    for kept in ["ua: self.ua,", "author: Author::new(Vec::new()),", "memo: None,", "laid: None,"] {
        assert!(next.contains(kept), "{kept}");
    }
    assert_eq!(next.matches("self.").count(), 1, "only the user-agent sheet is carried");
}
