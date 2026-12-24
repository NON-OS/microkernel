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

//! Any bytes as a page for reader mode, the address chosen by the first
//! byte. The extraction never panics and always ends (a hang is a libFuzzer
//! timeout); it keeps at most MAX_PARAS paragraphs, each of two words or
//! more; its word count is theirs; its title is at most 80 characters; and
//! it never holds more words than the page shows outside its scripts and
//! styles, so no text is read twice and none of a script is read.

#![no_main]

use capsule_browser_proofs::browser::dom::node::NodeKind;
use capsule_browser_proofs::browser::dom::{self, Dom};
use capsule_browser_proofs::browser::reader::extract::{extract, MAX_PARAS};
use libfuzzer_sys::fuzz_target;

const ADDRESSES: [&str; 4] = ["", "https://example.org/a/b", "about:blank", "http://[::1]:8080/x"];

/// Whether node `i` is under a script or style, walking up at most as many
/// parents as the tree has nodes.
fn hidden(d: &Dom, i: usize) -> bool {
    let mut at = d.nodes[i].parent;
    for _ in 0..d.nodes.len() {
        let Some(up) = d.nodes.get(at) else { return false };
        if up.kind == NodeKind::Element && matches!(up.tag.as_str(), "script" | "style") {
            return true;
        }
        if at == 0 {
            return false;
        }
        at = up.parent;
    }
    false
}

/// Words of the text nodes outside every script and style.
fn shown_words(d: &Dom) -> usize {
    (0..d.nodes.len())
        .filter(|&i| d.nodes[i].kind == NodeKind::Text && !hidden(d, i))
        .map(|i| d.nodes[i].text.split_whitespace().count())
        .sum()
}

fuzz_target!(|data: &[u8]| {
    let Some((&a, page)) = data.split_first() else { return };
    let d = dom::parse(page);
    let article = extract(&d, ADDRESSES[usize::from(a) % ADDRESSES.len()]);
    assert!(article.paras.len() <= MAX_PARAS, "{} paragraphs", article.paras.len());
    let mut counted = 0u32;
    for p in &article.paras {
        let n = p.text().split_whitespace().count();
        assert!(n >= 2, "a paragraph of {n} words: {:?}", p.text());
        counted += n as u32;
    }
    assert_eq!(article.words, counted, "the word count is not the paragraphs'");
    let title = article.title.chars().count();
    assert!(title <= 80, "a title of {title} characters");
    let shown = shown_words(&d);
    assert!(counted as usize <= shown, "{counted} words read from a page showing {shown}");
});
