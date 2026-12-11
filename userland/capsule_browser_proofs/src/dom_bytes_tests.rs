// NONOS Operating System (AGPL-3.0-or-later)
//! What the scripts of a page may copy into its document (NKA-2026-100): a
//! 1 MiB attribute cloned until refused never holds more than
//! MAX_SCRIPT_BYTES beyond the parse; a value or text replaced in a loop
//! gives its old bytes back and never runs dry; and every script path that
//! copies strings takes them from the budget first.

use crate::browser::dom::limits::MAX_SCRIPT_BYTES;
use crate::browser::dom::script_bytes::node_bytes;
use crate::browser::dom::{parse, Dom};

const GRAFT: &str = include_str!("../../capsule_browser/src/qjs_dom/graft.rs");
const TEXT: &str = include_str!("../../capsule_browser/src/qjs_dom/text.rs");
const CREATE: &str = include_str!("../../capsule_browser/src/qjs_dom/create.rs");

fn held(d: &Dom) -> usize {
    d.nodes.iter().map(node_bytes).sum()
}

fn div(d: &Dom) -> usize {
    d.nodes.iter().position(|n| n.tag == "div").expect("a div")
}

#[test]
fn a_megabyte_attribute_cloned_until_refused_stays_within_the_budget() {
    let mut d = parse(b"<html><body><div>x</div></body></html>");
    let at = div(&d);
    d.set_attr(at, "data-x", "y".repeat(1 << 20));
    let parsed = held(&d) - (1 << 20) - "data-x".len();
    let mut clones = 0;
    while d.clone_node(at, true).is_some() {
        clones += 1;
        assert!(clones < 1_000, "the budget never refused");
    }
    assert!(clones >= 10, "{clones}");
    assert!(d.script_bytes <= MAX_SCRIPT_BYTES);
    assert!(held(&d) <= parsed + MAX_SCRIPT_BYTES, "{} held", held(&d));
}

#[test]
fn a_value_replaced_in_a_loop_never_runs_dry() {
    let mut d = parse(b"<html><body><div>x</div></body></html>");
    let at = div(&d);
    for i in 0..100_000u32 {
        d.set_attr(at, "style", format!("left: {i}px; {}", "z".repeat(512)));
        assert!(d.nodes[at].attr("style").is_some_and(|v| v.starts_with(&format!("left: {i}px"))), "{i}");
    }
    let t = d.nodes[at].children[0];
    for i in 0..100_000u32 {
        assert!(d.set_text(t, format!("{i}{}", "w".repeat(512))), "{i}");
    }
}

#[test]
fn a_refused_write_changes_nothing() {
    let mut d = parse(b"<html><body><div>x</div></body></html>");
    let at = div(&d);
    d.set_attr(at, "a", "1".repeat(MAX_SCRIPT_BYTES - 64));
    d.set_attr(at, "b", "2".repeat(1 << 10));
    assert_eq!(d.nodes[at].attr("b"), None);
    let t = d.nodes[at].children[0];
    assert!(!d.set_text(t, "3".repeat(1 << 10)));
    assert_eq!(d.nodes[t].text, "x");
    d.set_attr(at, "a", String::new());
    d.set_attr(at, "b", "2".repeat(1 << 10));
    assert_eq!(d.nodes[at].attr("b").map(str::len), Some(1 << 10), "the replaced value gave its bytes back");
}

#[test]
fn every_script_copy_path_takes_from_the_budget_first() {
    let take = GRAFT.find("!dst.take_script_bytes(node_bytes(n), 0)").expect("graft charges");
    assert!(take < GRAFT.find("dst.nodes[nid].text = text;").expect("graft copies"));
    assert!(TEXT.contains("d.set_text(node as usize, cstr(text));"));
    assert!(TEXT.find("!d.take_script_bytes(text.len(), 0)") < TEXT.find("d.nodes[tid].text = text;"));
    assert!(CREATE.contains("Some(id) if d.set_text(id, cstr(text)) => id as i32,"));
}
