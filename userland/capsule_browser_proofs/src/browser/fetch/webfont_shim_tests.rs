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

//! The WebFont loader shim asks Google for a sheet only when the page's own
//! script calls the loader: the same call shown as text, in an article or a
//! code sample, asks nothing of anyone.

use super::webfont_shim::webfont_css_urls;
use crate::browser::dom;

const CALL: &str = "WebFont.load({ google: { families: ['Roboto:300,400', 'Open Sans'] } });";

#[test]
fn the_page_s_own_loader_call_asks_for_its_families() {
    let page = format!("<html><head><script>{CALL}</script></head><body>hi</body></html>");
    let urls = webfont_css_urls(&dom::parse(page.as_bytes()));
    assert_eq!(
        urls,
        [
            "https://fonts.googleapis.com/css?family=Roboto:300,400",
            "https://fonts.googleapis.com/css?family=Open+Sans"
        ]
    );
}

#[test]
fn the_call_shown_as_text_asks_nothing() {
    for wrap in ["<p>{}</p>", "<pre><code>{}</code></pre>", "<textarea>{}</textarea>", "{}"] {
        let page = format!("<html><body>{}</body></html>", wrap.replace("{}", CALL));
        let urls = webfont_css_urls(&dom::parse(page.as_bytes()));
        assert!(urls.is_empty(), "{wrap}: {urls:?}");
    }
}
