// NONOS Operating System (AGPL-3.0-or-later)
//! At-rules: @supports judged against the property of the engine
//! appliers, @container against the viewport width, deep @media, and
//! nesting with & and the implicit descendant.
//! The class tokens of an element in the rule index (NKA-2026-098): a 1 MiB class
//! attribute of distinct tokens is indexed in well under a second, as each
//! bucket is found once without comparing a token with every earlier one;
//! and repeated and colliding tokens still apply each rule once.

use alloc::format;
use alloc::string::String;
use std::time::{Duration, Instant};

use super::probe::Styles;

const RED: u32 = 0xffff_0000;
const GREEN: u32 = 0xff00_ff00;
const BLUE: u32 = 0xff00_00ff;

/// Distinct tokens up to just under the 1 MiB an attribute keeps, `last`
/// at the end.
fn tokens(last: &str) -> String {
    let mut s = String::with_capacity(1 << 20);
    let mut i = 0usize;
    while s.len() + 16 + last.len() < 1 << 20 {
        s.push_str(&format!("t{i:x} "));
        i += 1;
    }
    s.push_str(last);
    s
}

#[test]
fn a_megabyte_class_of_distinct_tokens_is_styled_quickly() {
    let css = ".t1 { color: #f00 } .t2 { font-weight: bold } .hit { color: #0f0 }";
    let html = format!("<style>{css}</style><p id=a class='{}'>a</p><p id=b class=hit>b</p>", tokens("hit"));
    let t = Instant::now();
    let s = Styles::of(&html);
    assert!(t.elapsed() < Duration::from_secs(5), "{:?}", t.elapsed());
    assert!(s.dom.nodes[s.node("a")].attr("class").is_some_and(|c| c.len() > 1 << 19), "the value was kept");
    assert_eq!(s.get("b").color, GREEN, "the page after it is still styled");
}

#[test]
fn repeated_tokens_apply_each_rule_once_and_every_class_counts() {
    let css = ".x { color: #f00 } .y { color: #00f } .x.y { color: #0f0 } .z { color: #f00 }";
    let s = Styles::of(&format!(
        "<style>{css}</style><p id=a class='x y x y x'>a</p><p id=b class='y y'>b</p><p id=c class='z x z'>c</p>"
    ));
    assert_eq!(s.get("a").color, GREEN);
    assert_eq!(s.get("b").color, BLUE);
    assert_eq!(s.get("c").color, RED);
}
