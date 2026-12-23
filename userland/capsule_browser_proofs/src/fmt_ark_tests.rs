// NONOS Operating System (AGPL-3.0-or-later)
//! The Noah's Ark clause: the list of active formatting elements holds at
//! most three of one tag and attribute set, so a fourth <b> is not reopened
//! in the next paragraph.

use crate::browser::dom::node::NodeKind;
use crate::browser::dom::parse;

fn count(html: &str, tag: &str) -> usize {
    let dom = parse(html.as_bytes());
    dom.nodes.iter().filter(|n| n.kind == NodeKind::Element && n.tag == tag).count()
}

#[test]
fn three_alike_are_reopened_and_a_fourth_is_not() {
    assert_eq!(count("<p><b><b><b>x<p>y", "b"), 6);
    assert_eq!(count("<p><b><b><b><b>x<p>y", "b"), 7);
    assert_eq!(count("<p><b><b><b><b class=k>x<p>y", "b"), 8, "a different set is apart");
}
