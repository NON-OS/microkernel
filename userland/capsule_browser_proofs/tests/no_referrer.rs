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

//! No request says where the reader came from. Whatever it fetches, a
//! page, a form sent, or what a page pulls in from any site, a request
//! carries the same few headers and none of them names another page:
//! no Referer, no Origin, and nothing else to tell one reader from the
//! next. The request is built from its own address alone, and no code of
//! the browser writes either header.

use std::fs;
use std::path::{Path, PathBuf};

use capsule_browser_proofs::browser::http::request::{build, build_keep_alive, Dest};
use capsule_browser_proofs::browser::url::parse;

const DESTS: [Dest; 5] = [Dest::Document, Dest::Image, Dest::Style, Dest::Script, Dest::Font];

/// The headers a request may carry, in the order it carries them.
const HEADERS: [&str; 9] = [
    "Host",
    "User-Agent",
    "Accept",
    "Accept-Language",
    "Accept-Encoding",
    "Cookie",
    "Connection",
    "Content-Type",
    "Content-Length",
];

fn names(req: &str) -> Vec<&str> {
    let head = req.split("\r\n\r\n").next().expect("a head");
    head.split("\r\n").skip(1).filter_map(|l| l.split(':').next()).collect()
}

/// Every request the builder makes for `url`: each kind, kept or not,
/// with and without a cookie, and the form a page sends.
fn every_request(url: &str) -> Vec<String> {
    let url = parse(url).expect("an address");
    let mut out = Vec::new();
    for dest in DESTS {
        for cookie in [None, Some("sid=1")] {
            out.push(build(&url, None, cookie, dest));
            out.push(build_keep_alive(&url, cookie, dest));
        }
    }
    out.push(build(
        &url,
        Some("q=1&from=https%3A%2F%2Fa.example%2F"),
        Some("sid=1"),
        Dest::Document,
    ));
    out
}

#[test]
fn no_request_carries_a_header_beyond_the_few() {
    for url in ["https://b.example/next?x=1", "http://tracker.example/p.gif"] {
        for req in every_request(url) {
            let got = names(&req);
            let mut at = 0;
            for n in &got {
                let i = HEADERS[at..].iter().position(|h| h == n);
                let i = i.unwrap_or_else(|| panic!("{n} is not one of the few:\n{req}"));
                at += i + 1;
            }
            for word in ["Referer", "Origin", "DNT", "Sec-", "X-", "Upgrade-Insecure"] {
                assert!(!req.contains(&format!("\r\n{word}")), "{word} sent:\n{req}");
            }
        }
    }
}

/* Two requests for one address are the same bytes whatever page asked:
 * the builder is given no page to name. */
#[test]
fn a_request_reads_the_same_from_any_page() {
    let a = every_request("https://b.example/next");
    let b = every_request("https://b.example/next");
    assert_eq!(a, b);
    let req = include_str!("../../capsule_browser/src/browser/http/request.rs");
    let sig = &req[req.find("fn request(").expect("request")..];
    let sig = &sig[..sig.find(") -> String").expect("end")];
    for p in [
        "url: &Url",
        "post: Option<&str>",
        "keep_alive: bool",
        "cookie: Option<&str>",
        "dest: Dest",
    ] {
        assert!(sig.contains(p), "{p}");
    }
    assert_eq!(sig.matches(':').count(), 5, "and nothing else to name a page by:\n{sig}");
}

fn browser_sources(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
    for entry in fs::read_dir(dir).expect("dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            browser_sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = fs::read_to_string(&path).expect("read");
            out.push((path, text));
        }
    }
}

#[test]
fn no_code_of_the_browser_writes_a_referrer() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_browser/src");
    let mut all = Vec::new();
    browser_sources(&root, &mut all);
    assert!(all.len() > 100, "the browser's sources are read");
    for (path, text) in all {
        let t = text.to_ascii_lowercase();
        for word in ["referer", "referrer", "\"origin:", "\\r\\norigin:"] {
            assert!(!t.contains(word), "{} names {word}", path.display());
        }
    }
}
