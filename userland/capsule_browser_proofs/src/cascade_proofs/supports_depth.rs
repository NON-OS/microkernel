// NONOS Operating System (AGPL-3.0-or-later)
//! @supports nesting is capped at eight levels, each not, and, or and
//! bare pair of parentheses counting as one.

use alloc::format;
use alloc::string::String;

use super::super::probe::Styles;

const BLUE: u32 = 0xff00_00ff;

fn holds(cond: &str) -> bool {
    let s =
        Styles::of(&format!("<style>@supports {cond}{{#a{{color:#0000ff}}}}</style><p id=a>a</p>"));
    s.get("a").color == BLUE
}

fn wrapped(n: usize, f: impl Fn(String) -> String) -> String {
    (0..n).fold(String::from("(display:block)"), |c, _| f(c))
}

#[test]
fn the_cap_counts_each_not() {
    let nots = |n: usize| holds(&format!("{}(display:block)", "not ".repeat(n)));
    assert!(nots(8) && !nots(7), "within the cap each not flips the answer");
    assert!(nots(10) && nots(11), "past it the chain is cut at the ninth");
}

#[test]
fn the_cap_counts_parentheses_and_each_and() {
    assert!(holds(&wrapped(8, |c| format!("({c})"))));
    assert!(!holds(&wrapped(9, |c| format!("({c})"))));
    assert!(holds(&wrapped(4, |c| format!("((display:block) and {c})"))));
    assert!(!holds(&wrapped(5, |c| format!("((display:block) and {c})"))));
}
