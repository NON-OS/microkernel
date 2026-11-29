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

//! Any bytes as a page's styles: a stylesheet, the same text as a style
//! attribute, and both cascaded over a page whose markup comes from the
//! input too. The parser and the cascade never panic and always end (a hang
//! is a libFuzzer timeout), and the cascade gives every node a style and
//! one slot in each per-node table, as the layout that reads them indexes
//! them.

#![no_main]

use capsule_browser_proofs::browser::css::{collect_css, compute, parse::parse};
use capsule_browser_proofs::browser::dom;
use libfuzzer_sys::fuzz_target;

/// A page with something for most selectors and properties to land on.
const PAGE: &str = "<html><head><title>t</title></head><body class=b id=top>\
<div class='a g' id=main><p lang=en>one <b>two</b> <a href=/x>link</a></p>\
<ul><li>1</li><li class=x>2</li><li>3</li></ul>\
<table><tr><td>c</td><td colspan=2>d</td></tr></table>\
<input type=text value=v><svg width=10><rect width=5 height=5></rect></svg>\
<noscript><p>n</p></noscript><span dir=rtl>e</span></div></body></html>";

fn cascade(d: &dom::Dom, css: &str) {
    let s = compute(d, css);
    let n = d.nodes.len();
    for i in 0..n {
        let _ = &s.styles[i];
        let _ = &s.pseudos[i];
    }
    assert_eq!(s.bg_images.len(), n);
    assert_eq!(s.svg_paint.len(), n);
    assert_eq!(s.grids.len(), n);
}

fuzz_target!(|data: &[u8]| {
    // Up to the first NUL is markup of the page's own; the rest is CSS.
    let (markup, css) = match data.iter().position(|&b| b == 0) {
        Some(at) => (&data[..at], &data[at + 1..]),
        None => (&[][..], data),
    };
    let css = String::from_utf8_lossy(css);
    let _ = parse(&css);

    let page = dom::parse(PAGE.as_bytes());
    cascade(&page, &css);

    // The same text inline, where the declaration parser reads it alone.
    let mut inline = String::from("<div style=\"");
    inline.push_str(&css.replace('"', "&quot;"));
    inline.push_str("\">x<p>y</p></div>");
    cascade(&dom::parse(inline.as_bytes()), "");

    if !markup.is_empty() {
        let own = dom::parse(markup);
        let sheets = collect_css(&own);
        cascade(&own, &sheets);
        cascade(&own, &css);
    }
});
