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

//! What the browser can send and keep, held to what the person asked for.
//!
//! Every place in its source that opens a connection, asks for a name, or
//! writes to disk is listed here with why it is there; one that is not
//! listed fails the run until someone has looked at it and said why it may
//! be. The disk keeps the person's bookmarks, tab groups, reader and
//! appearance settings and search choice, and the files they downloaded:
//! no history, no cookies, no visit of any kind. No host is fetched that
//! the person or the page they opened did not name.

use std::path::{Path, PathBuf};

fn source() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_browser/src");
    let mut out = Vec::new();
    walk(&root, &root, &mut out);
    assert!(out.len() > 500, "the browser's source was not found");
    out
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    let mut entries: Vec<PathBuf> =
        std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk(root, &p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            out.push((rel, std::fs::read_to_string(&p).unwrap()));
        }
    }
}

/// Each file whose code (comments left out) holds `needle`.
fn holding(needle: &str) -> Vec<String> {
    let mut at = Vec::new();
    for (rel, text) in source() {
        let code = text.lines().filter(|l| {
            let t = l.trim_start();
            !(t.starts_with("//") || t.starts_with("/*") || t.starts_with('*'))
        });
        if code.into_iter().any(|l| l.contains(needle)) {
            at.push(rel);
        }
    }
    at
}

fn only(needle: &str, allowed: &[&str]) {
    let at = holding(needle);
    let extra: Vec<_> = at.iter().filter(|r| !allowed.contains(&r.as_str())).collect();
    assert!(extra.is_empty(), "{needle} is used where nothing says why: {extra:?}");
    for a in allowed {
        assert!(at.iter().any(|r| r == a), "{needle}: {a} no longer uses it; take it off");
    }
}

#[test]
fn only_the_person_s_own_record_and_their_downloads_are_written() {
    /* The record of bookmarks, groups and settings, and a download. */
    for call in ["vfs::write_file(", "vfs::write_new(", "vfs::persist(", "vfs::mkdir("] {
        let allowed: &[&str] = match call {
            "vfs::write_file(" => &["browser/shell/store/save.rs"],
            "vfs::write_new(" => &["browser/shell/save_vfs.rs"],
            _ => &["browser/shell/store/save.rs", "browser/shell/save_vfs.rs"],
        };
        only(call, allowed);
    }
    only("save_vfs::save(", &["browser/app/dl_save.rs"]);
    let codec = include_str!("../../capsule_browser/src/browser/shell/store/codec.rs");
    let at = codec.find("pub struct Persisted {").expect("the record");
    let fields: Vec<&str> = codec[at..]
        .lines()
        .skip(1)
        .take_while(|l| !l.starts_with('}'))
        .map(|l| l.trim().split(':').next().unwrap().trim_start_matches("pub "))
        .collect();
    assert_eq!(fields, ["bookmarks", "groups", "reader", "appearance", "search"]);
}

#[test]
fn a_file_a_script_sent_the_tab_to_is_not_written() {
    let finish = include_str!("../../capsule_browser/src/browser/fetch/finish.rs");
    assert!(finish.contains("let got = match state.ui.asked {"));
    assert!(finish.contains("false => unasked(url.clone(), resp.body.len()),"));
    let script = include_str!("../../capsule_browser/src/browser/event/script_nav.rs");
    assert!(script.contains("state.ui.origin = Origin::Auto;\n            state.ui.asked = false;"));
    let nav = include_str!("../../capsule_browser/src/browser/app/nav.rs");
    assert!(nav.contains("state.focus_page(None);\n        state.ui.asked = true;"));
    /* A redirect keeps whoever started the load. */
    let redirect = include_str!("../../capsule_browser/src/browser/fetch/redirect.rs");
    assert!(!redirect.contains("asked"));
    only("ui.asked = true", &["browser/app/nav.rs"]);
    only("ui.asked = false", &["browser/event/script_nav.rs"]);
}

#[test]
fn every_connection_is_one_the_person_or_their_page_asked_for() {
    /* A navigation, a redirect or relaunch of it, and a page's own images,
     * scripts, sheets and fonts; a proxy asked again for the same request. */
    only("w.open(", &["browser/fetch/open.rs", "browser/fetch/socks/hold.rs"]);
    only(
        "use crate::browser::fetch::open::open;",
        &[
            "browser/fetch/nav/load.rs",
            "browser/fetch/nav/relaunch_nav.rs",
            "browser/fetch/pool/start.rs",
        ],
    );
    only(
        "state.pool.start(",
        &[
            "browser/fetch/launch/start_image.rs",
            "browser/fetch/launch/launch_scripts.rs",
            "browser/fetch/launch/launch_css.rs",
        ],
    );
    /* A name is asked of net.dns from the dial alone, and of no one else. */
    only("w.resolve(", &["browser/fetch/connect.rs"]);
    assert!(holding("CONNECT_HOST").is_empty(), "a name handed to net.sockets to look up");
}

#[test]
fn no_host_is_named_but_these_and_none_is_fetched_unasked() {
    /* Each address the code names, and why it is there. */
    let named: &[(&str, &str)] = &[
        ("https://html.duckduckgo.com", "the search engine, asked only when the person searches"),
        ("https://fonts.googleapis.com", "a sheet the page's own WebFont.load script names"),
        ("https://example.org/search", "the placeholder of the search setting, never fetched"),
        ("http://neverssl.com", "a start page shortcut, loaded only when clicked"),
        ("http://example.com", "a start page shortcut, loaded only when clicked"),
        ("http://info.cern.ch", "a start page shortcut, loaded only when clicked"),
        ("http://httpforever.com", "a start page shortcut, loaded only when clicked"),
        ("http://www.w3.org", "doctype and namespace names, compared, never fetched"),
        ("http://www.ibm.com", "a doctype name, compared, never fetched"),
    ];
    let mut seen = Vec::new();
    for (rel, text) in source() {
        for line in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
            for (i, _) in line.match_indices("\"http") {
                let rest = &line[i + 1..];
                let end = rest.find(['"', '%']).unwrap_or(rest.len());
                let url = &rest[..end];
                let Some(after) = url.strip_prefix("http://").or(url.strip_prefix("https://"))
                else {
                    continue;
                };
                if after.is_empty() {
                    continue;
                }
                let host = &url[..url.len() - after.len() + after.find('/').unwrap_or(after.len())];
                let known = named.iter().any(|(n, _)| url.starts_with(n) || n.starts_with(host));
                assert!(known, "{rel} names {url}, with nothing to say why");
                seen.push(url.to_string());
            }
        }
    }
    for (n, why) in named {
        assert!(seen.iter().any(|s| s.starts_with(n)), "{n} ({why}) is no longer named");
    }
}
