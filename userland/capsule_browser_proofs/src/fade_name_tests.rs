// NONOS Operating System (AGPL-3.0-or-later)
//! The gradient of a mask after a non-ASCII character (NKA-2026-105): for every
//! character from U+0001 to U+FFFF and a few past it but the name
//! and the value parentheses and commas, placed before
//! "linear-gradient(" in a mask value, the browser finds the same gradient
//! as without it, and no slice splits the character.

use crate::browser::layout::fade_table::fade_id;

const GRADIENT: &str = "linear-gradient(red, blue)";

#[test]
fn any_character_before_the_gradient_name_leaves_the_gradient() {
    let plain = fade_id(&format!("x {GRADIENT}"));
    assert_ne!(plain, 0);
    let extra = ['\u{10000}', '\u{1F600}', '\u{10FFFF}'];
    let chars = (1u32..=0xFFFF).filter_map(char::from_u32).chain(extra);
    for c in chars {
        /* Part of the name, or the structure of the value. */
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '(' | ')' | ',') {
            continue;
        }
        for v in [format!("{c}{GRADIENT}"), format!("a{c}{c}{GRADIENT}"), format!("{GRADIENT}, {c}{GRADIENT}")] {
            assert_ne!(fade_id(&v), 0, "{:?}", v);
        }
        assert_eq!(fade_id(&format!("{c}{GRADIENT}")), plain, "U+{:04X}", c as u32);
    }
}

#[test]
fn the_audit_value_styles_without_ending_the_browser() {
    let page = "<p id=a style='mask-image: \u{e9}linear-gradient(red, blue)'>a</p>\
                <style>p { -webkit-mask: \u{fffd}radial-gradient(red, blue) }</style>";
    let s = crate::cascade_proofs::probe::Styles::of(page);
    let _ = s.get("a");
}
