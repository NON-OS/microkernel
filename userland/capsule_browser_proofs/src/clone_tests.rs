// NONOS Operating System (AGPL-3.0-or-later)
//! Proofs over copying a node: a template can become a row.

use crate::browser::dom::node::NodeKind;
use crate::browser::dom::parse;

#[test]
fn a_shallow_copy_leaves_the_contents_behind() {
    let mut dom = parse(b"<li class=\"row\"><span>text</span></li>");
    let row = dom.nodes.iter().position(|n| n.tag == "li").expect("row");
    let copy = dom.clone_node(row, false).expect("copy");

    assert_eq!(dom.nodes[copy].tag, "li");
    assert_eq!(dom.nodes[copy].attr("class"), Some("row"), "attributes were not copied");
    assert!(dom.nodes[copy].children.is_empty(), "a shallow copy took the subtree");
}

#[test]
fn a_deep_copy_takes_the_whole_subtree() {
    // The template case: a page writes the shape once and every row is a
    // copy of it.
    let mut dom = parse(b"<template><li class=\"row\"><span>name</span><b>x</b></li></template>");
    let row = dom.nodes.iter().position(|n| n.tag == "li").expect("row");
    let copy = dom.clone_node(row, true).expect("copy");

    let kids: Vec<String> =
        dom.nodes[copy].children.iter().map(|&c| dom.nodes[c].tag.clone()).collect();
    assert_eq!(kids, ["span", "b"], "the subtree did not come with it");
    let span = dom.nodes[copy].children[0];
    let text = dom.nodes[span].children.first().copied().expect("text");
    assert_eq!(dom.nodes[text].text, "name", "text was not copied");
}

#[test]
fn a_copy_is_not_in_the_document_until_it_is_placed() {
    // A copy the caller has not placed must not show up on the page. If it
    // did, every template a script copied would render twice.
    let mut dom = parse(b"<div><li>row</li></div>");
    let root = dom.nodes.iter().position(|n| n.tag == "div").expect("root");
    let row = dom.nodes.iter().position(|n| n.tag == "li").expect("row");
    let before = dom.nodes[root].children.len();

    let copy = dom.clone_node(row, true).expect("copy");
    assert_eq!(dom.nodes[root].children.len(), before, "the copy attached itself");

    assert!(dom.place(root, copy, usize::MAX));
    assert_eq!(dom.nodes[root].children.len(), before + 1);
}

#[test]
fn copying_a_copy_does_not_share_it() {
    // Writing to one copy must not change the other, or a list of rows built
    // from one template would show the same text in every row.
    let mut dom = parse(b"<li><span>a</span></li>");
    let row = dom.nodes.iter().position(|n| n.tag == "li").expect("row");
    let first = dom.clone_node(row, true).expect("first");
    let second = dom.clone_node(row, true).expect("second");
    assert_ne!(first, second);

    let inner = dom.nodes[first].children[0];
    let text = dom.nodes[inner].children[0];
    dom.nodes[text].text = "changed".into();

    let other_inner = dom.nodes[second].children[0];
    let other_text = dom.nodes[other_inner].children[0];
    assert_eq!(dom.nodes[other_text].text, "a", "the copies share a node");
}

#[test]
fn a_copy_of_a_text_node_carries_its_text() {
    let mut dom = parse(b"<p>hello</p>");
    let text = dom.nodes.iter().position(|n| n.kind == NodeKind::Text).expect("text");
    let copy = dom.clone_node(text, false).expect("copy");
    assert_eq!(dom.nodes[copy].text, "hello");
    assert!(dom.nodes[copy].kind == NodeKind::Text, "the kind was not copied");
}
