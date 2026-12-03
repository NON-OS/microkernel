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

//! Input built to exhaust the parser: deep nesting, unmatched end tags and
//! misnested formatting each stay bounded and leave a well-formed tree.

use std::time::Instant;

use crate::browser::dom::limits::MAX_DEPTH;
use crate::shape::{all, check, depth, doc};

#[test]
fn nesting_stops_at_the_depth_cap_and_keeps_every_element() {
    let d = doc(&("<div>".repeat(10_000) + "end"));
    check(&d);
    assert!(depth(&d) <= MAX_DEPTH + 1, "depth {}", depth(&d));
    assert_eq!(all(&d, "div").len(), 10_000);
    assert!(d.nodes.iter().any(|n| n.text == "end"));
}

#[test]
fn unmatched_end_tags_under_a_deep_stack_cost_constant_time() {
    let html = "<div>".repeat(300) + &"</span>".repeat(300_000) + "x";
    let start = Instant::now();
    let d = doc(&html);
    let took = start.elapsed().as_millis();
    check(&d);
    assert!(took < 2_000, "300,000 unmatched end tags took {took} ms");
}

#[test]
fn misnested_formatting_floods_stay_bounded() {
    let html = "<b><i>".repeat(20_000) + "<p>x" + &"</b></i>".repeat(20_000);
    let start = Instant::now();
    let d = doc(&html);
    let took = start.elapsed().as_millis();
    check(&d);
    assert!(depth(&d) <= MAX_DEPTH + 1);
    assert!(took < 2_000, "formatting flood took {took} ms");
}

/// Table, tbody, tr and td fill the stack to the cap; the span closes the
/// cell to make room. `</tbody>` must not then drain the root, nor the `<a>`s
/// underflow the adoption agency.
#[test]
fn a_cell_at_the_depth_cap_keeps_the_root_open() {
    let html = "<div>".repeat(250) + "<table><td><span></tbody><a>x<div><a>end";
    let d = doc(&html);
    check(&d);
    assert!(depth(&d) <= MAX_DEPTH + 1, "depth {}", depth(&d));
    let roots: Vec<&str> = d.nodes[0].children.iter().map(|&c| d.nodes[c].tag.as_str()).collect();
    assert_eq!(roots, ["html"], "the document root has other children");
    let body = all(&d, "body");
    assert_eq!(body.len(), 1);
    let end = d.nodes.iter().position(|n| n.text == "end").expect("text after the cell");
    let mut at = end;
    while at != 0 && at != body[0] {
        at = d.nodes[at].parent;
    }
    assert_eq!(at, body[0], "text after the cell left the body");
}
