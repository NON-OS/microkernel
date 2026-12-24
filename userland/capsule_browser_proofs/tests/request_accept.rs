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

//! Each request carries the Accept Firefox 128 sends for what it fetches,
//! so it reads as the browser its User-Agent names: a page, an image, a
//! stylesheet, a script or a font each ask as Firefox asks.

use capsule_browser_proofs::browser::http::request::{build, build_keep_alive, Dest};
use capsule_browser_proofs::browser::url::parse;

const ALL: [(Dest, &str); 5] = [
    (Dest::Document, "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8"),
    (Dest::Image, "image/avif,image/webp,image/png,image/svg+xml,image/*;q=0.8,*/*;q=0.5"),
    (Dest::Style, "text/css,*/*;q=0.1"),
    (Dest::Script, "*/*"),
    (Dest::Font, "application/font-woff2;q=1.0,application/font-woff;q=0.9,*/*;q=0.8"),
];

fn accept(req: &str) -> Vec<&str> {
    req.split("\r\n").filter_map(|l| l.strip_prefix("Accept: ")).collect()
}

#[test]
fn each_kind_of_fetch_asks_as_firefox_asks() {
    let url = parse("https://example.org/a").expect("an address");
    for (dest, want) in ALL {
        assert_eq!(dest.accept(), want, "{dest:?}");
        assert_eq!(accept(&build(&url, None, None, dest)), [want], "{dest:?}");
        assert_eq!(accept(&build_keep_alive(&url, None, dest)), [want], "{dest:?} kept");
    }
    let form = build(&url, Some("q=1"), None, Dest::Document);
    assert_eq!(accept(&form), [ALL[0].1], "a form post is a navigation");
}

#[test]
fn the_other_headers_stay_as_they_were_in_their_order() {
    let url = parse("http://example.org/a").expect("an address");
    let req = build_keep_alive(&url, Some("sid=1"), Dest::Image);
    let names: Vec<&str> = req
        .split("\r\n")
        .skip(1)
        .filter_map(|l| l.split(':').next())
        .filter(|n| !n.is_empty())
        .collect();
    assert_eq!(
        names,
        [
            "Host",
            "User-Agent",
            "Accept",
            "Accept-Language",
            "Accept-Encoding",
            "Cookie",
            "Connection"
        ]
    );
}

/* A fetch says what it is for by how it was marked, and every place that
 * starts one passes the kind it starts, so a kept connection, which sends
 * at once, asks with the right Accept too. */
#[test]
fn every_start_names_what_it_fetches() {
    let plain = include_str!("../../capsule_browser/src/browser/fetch/plain/request.rs");
    for (flag, dest) in [
        ("f.image.is_some()", "Image"),
        ("f.css", "Style"),
        ("f.font != 0", "Font"),
        ("f.script", "Script"),
    ] {
        assert!(plain.contains(&format!("_ if {flag} => Dest::{dest},")), "{flag}");
    }
    for (src, dest) in [
        (
            include_str!("../../capsule_browser/src/browser/fetch/launch/start_image.rs"),
            "Dest::Image",
        ),
        (
            include_str!("../../capsule_browser/src/browser/fetch/launch/launch_scripts.rs"),
            "Dest::Script",
        ),
        (
            include_str!("../../capsule_browser/src/browser/fetch/launch/launch_css.rs"),
            "Dest::Style",
        ),
        (
            include_str!("../../capsule_browser/src/browser/fetch/launch/launch_css.rs"),
            "Dest::Font",
        ),
        (include_str!("../../capsule_browser/src/browser/fetch/nav/load.rs"), "Dest::Document"),
    ] {
        assert!(src.contains(dest), "{dest}");
    }
}

/* The codings asked for are the ones the response path undoes, br among
 * them now that it decodes Brotli; Firefox 128 also asks for zstd, which
 * the browser cannot undo and so does not ask for. */
#[test]
fn it_asks_for_the_codings_it_undoes_and_no_other() {
    let url = parse("http://example.org/a").expect("an address");
    let req = build(&url, None, None, Dest::Document);
    let enc: Vec<&str> =
        req.split("\r\n").filter_map(|l| l.strip_prefix("Accept-Encoding: ")).collect();
    assert_eq!(enc, ["gzip, deflate, br"]);
    let codings = include_str!("../../capsule_browser/src/browser/http/response/codings.rs");
    for name in ["b\"gzip\"", "b\"deflate\"", "b\"br\""] {
        assert!(codings.contains(&format!("is({name})")), "{name} is undone");
    }
    assert!(!codings.contains("zstd"), "no zstd to ask for");
}
