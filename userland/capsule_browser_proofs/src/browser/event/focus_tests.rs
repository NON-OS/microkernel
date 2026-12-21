// NONOS Operating System (AGPL-3.0-or-later)
//! What the keyboard reaches on a page: Tab stops on every control a click
//! acts on and on every link, in document order, and nothing else; a
//! reached element's ring is the box round all it laid out, and Enter on
//! it follows the link it sits in.

use super::field_at::focusable;
use crate::browser::dom;
use crate::render::render_full;

const PAGE: &str = "<p>intro <a href=/one>one</a></p>\
    <form><input name=q><input type=checkbox><select><option>a</select>\
    <button>go</button><button type=button>menu</button><input type=hidden></form>\
    <a name=anchor>not a link</a><a href=/two><span>two</span> <b>words</b></a>";

fn stops(d: &dom::Dom) -> Vec<String> {
    let name = |i: usize| match d.nodes[i].attr("type") {
        Some(t) => format!("{}:{t}", d.nodes[i].tag),
        None => d.nodes[i].tag.clone(),
    };
    (1..d.nodes.len()).filter(|&i| focusable(d, i)).map(name).collect()
}

#[test]
fn tab_stops_on_each_link_and_control_in_document_order() {
    let d = dom::parse(PAGE.as_bytes());
    let want = ["a", "input", "input:checkbox", "select", "button", "a"];
    assert_eq!(stops(&d), want);
}

#[test]
fn a_reached_link_rings_all_it_laid_out_and_knows_its_href() {
    let (mut d, doc) = render_full(PAGE, (800, 600), &|_| None);
    d.record_rects(doc.frags.iter().map(|f| (f.node, f.x, f.y, f.w, f.h)));
    let two = d.nodes.iter().rposition(|n| n.tag == "a").unwrap();
    let span = d.nodes.iter().position(|n| n.tag == "span").unwrap();
    let b = d.nodes.iter().position(|n| n.tag == "b").unwrap();
    assert_eq!(d.link_of(two), Some("/two"));
    assert_eq!(d.link_of(span + 1), Some("/two"), "the text inside follows it too");
    let ring = d.focus_box(two).expect("the link was laid out");
    for inner in [span, b] {
        let r = d.focus_box(inner).expect("its words were laid out");
        assert!(r[0] >= ring[0] && r[0] + r[2] <= ring[0] + ring[2], "{r:?} in {ring:?}");
        assert!(r[1] >= ring[1] && r[1] + r[3] <= ring[1] + ring[3], "{r:?} in {ring:?}");
    }
    let anchor = d.nodes.iter().position(|n| n.attr("name") == Some("anchor")).unwrap();
    assert_eq!(d.link_of(anchor), None);
}
