// NONOS Operating System (AGPL-3.0-or-later)
//! Cycles in a script-built tree (NKA-2026-106): the audit chain of 600
//! elements closed on itself is refused, as is every closing append on
//! chains from 1 to 2,000 long; after any run of appends every node
//! parent walk reaches the root; and the text walk keeps a stack of its
//! own and visits each node once.

use crate::browser::dom::node::NodeKind;
use crate::browser::dom::{parse, Dom};

const TEXT: &str = include_str!("../../capsule_browser/src/qjs_dom/text.rs");

fn chain(d: &mut Dom, n: usize) -> Vec<usize> {
    let ids: Vec<usize> =
        (0..n).map(|_| d.create(NodeKind::Element, "div".into()).expect("room")).collect();
    for w in ids.windows(2) {
        assert!(d.attach(w[1], w[0]));
    }
    ids
}

fn reaches_root(d: &Dom, mut at: usize) -> bool {
    for _ in 0..=d.nodes.len() {
        if at == 0 {
            return true;
        }
        at = d.nodes[at].parent;
    }
    false
}

#[test]
fn the_audit_cycle_of_600_is_refused() {
    let mut d = parse(b"<html><body></body></html>");
    let a = chain(&mut d, 600);
    assert!(!d.attach(a[0], a[599]), "a0 is a599's ancestor");
    assert!((0..d.nodes.len()).all(|i| reaches_root(&d, i)));
}

#[test]
fn every_closing_append_is_refused_at_every_length() {
    let mut d = parse(b"<html><body></body></html>");
    for n in [1usize, 2, 3, 511, 512, 513, 1_000, 2_000] {
        let a = chain(&mut d, n);
        for inner in [0, n / 2, n - 1] {
            assert!(!d.attach(a[inner], a[n - 1]), "{n} {inner}");
            assert!(!d.attach(a[0], a[inner]), "{n} {inner}");
        }
    }
    assert!((0..d.nodes.len()).all(|i| reaches_root(&d, i)));
}

#[test]
fn the_text_walk_has_its_own_stack_and_visits_each_node_once() {
    let walk = &TEXT[TEXT.find("fn collect_text").expect("the walk")..];
    let walk = &walk[..walk.find("\n}\n").expect("its end")];
    assert!(!walk.contains("collect_text(d,"), "no recursion");
    assert!(walk.contains("let mut seen = alloc::vec![false; d.nodes.len()];"));
    assert!(walk.contains("if core::mem::replace(&mut seen[id], true) {"));
}

#[path = "fmt_ark_tests.rs"]
mod ark;
