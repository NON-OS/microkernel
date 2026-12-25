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

#![cfg(test)]
//! One site never reads another's cookies: not in the header a request
//! carries, not through `document.cookie`, and not by naming a host that
//! only ends in the other site's name. Hosts of one site share a cookie set
//! for the site's domain; no other host does. A page's script reads the
//! cookies of the address the page was committed at, which no script can
//! move, and what a page pulls in from a kept connection is judged first
//! party as a fresh one is.

use std::fs;
use std::path::{Path, PathBuf};

use crate::browser::cookie::jar::Jar;
use crate::browser::cookie::parse::{parse, Origin};

const NOW: i64 = 1_791_028_800;

fn at(host: &str) -> Origin<'_> {
    Origin { host, path: "/", secure: true }
}

fn set(jar: &mut Jar, line: &str, from: &str, script: bool) -> bool {
    match parse(line, &at(from), NOW, script) {
        Some(c) => jar.set(c, true, script, NOW),
        None => false,
    }
}

fn header(jar: &Jar, host: &str) -> String {
    jar.header(host, "/", true, false, NOW)
}

fn script(jar: &Jar, host: &str) -> String {
    jar.header(host, "/", true, true, NOW)
}

#[test]
fn a_host_only_cookie_reaches_its_own_host_alone() {
    let mut jar = Jar::new();
    assert!(set(&mut jar, "sid=a1", "shop.alpha.example", false));
    assert!(set(&mut jar, "pref=a2", "shop.alpha.example", true));
    assert_eq!(header(&jar, "shop.alpha.example"), "sid=a1; pref=a2");
    assert_eq!(script(&jar, "shop.alpha.example"), "sid=a1; pref=a2");
    for other in [
        "beta.example",
        "alpha.example",
        "www.shop.alpha.example",
        "evilshop.alpha.example",
        "shop.alpha.example.beta.example",
        "shop.alpha.examplex",
    ] {
        assert_eq!(header(&jar, other), "", "{other} is sent nothing");
        assert_eq!(script(&jar, other), "", "{other} reads nothing");
    }
}

#[test]
fn a_site_s_domain_cookie_reaches_its_hosts_and_no_other_site() {
    let mut jar = Jar::new();
    assert!(set(&mut jar, "sid=a1; Domain=alpha.example", "www.alpha.example", false));
    for own in ["alpha.example", "www.alpha.example", "a.b.alpha.example"] {
        assert_eq!(header(&jar, own), "sid=a1", "{own} is of the site");
    }
    for other in ["beta.example", "notalpha.example", "alpha.example.beta.example"] {
        assert_eq!(header(&jar, other), "", "{other} is another site");
        assert_eq!(script(&jar, other), "", "{other} reads nothing");
    }
}

#[test]
fn no_site_sets_a_cookie_another_reads() {
    let mut jar = Jar::new();
    for (line, from) in [
        ("x=1; Domain=beta.example", "alpha.example"),
        ("x=1; Domain=example", "alpha.example"),
        ("x=1; Domain=co.uk", "alpha.co.uk"),
        ("x=1; Domain=github.io", "alpha.github.io"),
        ("x=1; Domain=lpha.example", "alpha.example"),
    ] {
        assert!(!set(&mut jar, line, from, false), "{line} from {from}");
        assert!(!set(&mut jar, line, from, true), "{line} from a script on {from}");
    }
    for host in ["beta.example", "beta.co.uk", "beta.github.io", "lpha.example"] {
        assert_eq!(header(&jar, host), "", "{host}");
    }
}

#[test]
fn a_script_never_reads_an_http_only_cookie_of_its_own_site() {
    let mut jar = Jar::new();
    assert!(set(&mut jar, "sid=a1; HttpOnly", "alpha.example", false));
    assert!(set(&mut jar, "ui=dark", "alpha.example", false));
    assert_eq!(header(&jar, "alpha.example"), "sid=a1; ui=dark");
    assert_eq!(script(&jar, "alpha.example"), "ui=dark");
    assert!(!set(&mut jar, "sid=forged", "alpha.example", true), "nor overwrites one");
    assert!(!set(&mut jar, "tok=1; HttpOnly", "alpha.example", true), "nor sets one");
    assert_eq!(header(&jar, "alpha.example"), "sid=a1; ui=dark");
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_browser/src")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("dir").flatten() {
        let p = e.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/* The files of the capsule whose text holds `needle`, relative to src. */
fn naming(needle: &str) -> Vec<String> {
    let mut files = Vec::new();
    rust_files(&root(), &mut files);
    let mut hits: Vec<String> = files
        .iter()
        .filter(|p| fs::read_to_string(p).is_ok_and(|t| t.contains(needle)))
        .map(|p| p.strip_prefix(root()).unwrap().to_string_lossy().replace('\\', "/"))
        .collect();
    hits.sort();
    hits
}

#[test]
fn document_cookie_reads_the_committed_address_which_no_script_moves() {
    let bridge = fs::read_to_string(root().join("qjs_bridge/cookie.rs")).expect("bridge");
    assert_eq!(bridge.matches("url::parse(&dom(host).base)").count(), 2, "get and set");
    assert_eq!(bridge.matches("cookie::script_").count(), 2);
    /* The document's address is written once, at commit, from the address
     * the navigation landed at; a <base> element or a script never moves it. */
    assert_eq!(naming("dom.base = "), ["browser/fetch/commit_html.rs"]);
    assert_eq!(naming("state.base = Some("), ["browser/fetch/nav/commit_nav.rs"]);
    let commit = fs::read_to_string(root().join("browser/fetch/nav/commit_nav.rs")).unwrap();
    assert!(commit.contains("state.base = Some(job.url.clone());"));
}

#[test]
fn a_kept_connection_is_judged_first_party_as_a_fresh_one_is() {
    let start = fs::read_to_string(root().join("browser/fetch/pool/start.rs")).unwrap();
    assert!(start.contains("let cookies = crate::browser::cookie::first_party(&url);"));
    assert!(start.contains("let reach = cookies.then_some(crate::browser::cookie::Reach::Same);"));
    assert!(start.contains("reuse(w, idle, url.clone(), reach, dest)"));
    let reuse = fs::read_to_string(root().join("browser/fetch/reuse.rs")).unwrap();
    assert!(reuse.contains(".map(|reach| crate::browser::cookie::request_header("));
    assert!(reuse.contains("f.cookies = cookies.is_some();"), "what it answers is kept only then");
    /* Only a navigation's own fetch starts with its cookies on. */
    assert_eq!(naming("cookies: true"), ["browser/fetch/types/fetch_new.rs"]);
}
