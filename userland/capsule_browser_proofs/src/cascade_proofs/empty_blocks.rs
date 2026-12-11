// NONOS Operating System (AGPL-3.0-or-later)
//! Empty nested blocks (NKA-2026-099): each resolves and parses its
//! the selectors of the parent, so each now pays for that text from the sheet
//! work budget, and an 8 MiB sheet of them under a 64 KiB selector list
//! ends in bounded time; ordinary nesting still parses.

use alloc::format;
use alloc::string::String;
use std::time::Instant;

use crate::browser::css::parse::parse;

const PAGE_CSS: usize = 8 << 20;

#[test]
fn an_eight_mib_sheet_of_empty_nested_blocks_ends_in_bounded_time() {
    let one = format!(".a{}#b > c:not(.d) ~ e", "x".repeat(230));
    let list = vec![one.as_str(); 256].join(",");
    assert!(list.len() > 60 << 10 && list.len() < 64 << 10);
    let mut css = format!("{list}{{");
    css.push_str(&"&{}".repeat((PAGE_CSS - css.len()) / 3));
    css.push('}');
    let t = Instant::now();
    let rules = parse(&css);
    assert!(t.elapsed().as_millis() < 30_000, "{} ms", t.elapsed().as_millis());
    assert!(rules.iter().all(|r| r.selectors.len() <= 256));
}

#[test]
fn ordinary_nesting_still_parses() {
    let rules = parse(".a{color:red; &:hover{color:blue} .b &{color:green} @media all{&{color:#fff}}}");
    let style: Vec<usize> = rules.iter().map(|r| r.selectors.len()).filter(|&n| n > 0).collect();
    assert_eq!(style, [1, 1, 1, 1]);
    let deep: String = "&{".repeat(15) + "color:red" + &"}".repeat(15);
    assert!(parse(&format!(".x{{{deep}}}")).iter().any(|r| !r.selectors.is_empty()));
}
