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

//! Any bytes as a page: the document parser, a fragment parsed in a few
//! contexts, and the text-flow reader. They never panic and always end (a
//! hang is a libFuzzer timeout), and every tree they build is whole: each
//! node parent and children are nodes of the tree, and each child names
//! the node that lists it as its parent.

#![no_main]

use capsule_browser_proofs::browser::dom::{self, Dom};
use capsule_browser_proofs::browser::html::text::parse_text;
use libfuzzer_sys::fuzz_target;

fn whole(d: &Dom) {
    let n = d.nodes.len();
    for (i, node) in d.nodes.iter().enumerate() {
        assert!(node.parent < n || i == 0, "node {i}'s parent {} of {n}", node.parent);
        for &c in &node.children {
            assert!(c < n, "node {i}'s child {c} of {n}");
            assert_eq!(d.nodes[c].parent, i, "child {c} of {i} names another parent");
        }
    }
}

fuzz_target!(|data: &[u8]| {
    whole(&dom::parse(data));
    for context in ["body", "table", "template", "svg"] {
        whole(&dom::parse_fragment(data, context));
    }
    let _ = parse_text(data);
});
