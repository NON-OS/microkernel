// NONOS Operating System (AGPL-3.0-or-later)
//! An image too small on both sides grown to its minimums yet held to its
//! max width, a flex row's gaps between its items only, and a vertical
//! gradient one row tall or scrolled part way above the top.

use nonos_app_skeleton::PaintBuffer;

use crate::browser::clip::gradient_v;
use crate::browser::ui::rect::Rect;
use crate::probe::Page;

use super::size;

#[test]
fn growing_to_both_minimums_still_holds_the_max_width() {
    assert_eq!(size("min-width:20px;min-height:40px;max-width:30px", (10, 10)), [30, 40]);
}

#[test]
fn a_flex_row_has_a_gap_between_items_only() {
    let item = "<div style='width:50px;height:1px;flex:none'></div>";
    let html = format!(
        "<body style=margin:0><div id=w style=float:left>\
         <div style='display:flex;column-gap:10px'>{item}{item}{item}</div></div></body>"
    );
    assert_eq!(Page::at(&html, (800, 600)).rect("w")[2], 170);
}

fn paint(r: Rect) -> Vec<u32> {
    let mut px = vec![0u32; 4 * 12];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: 4, width: 4, height: 12 };
    gradient_v(&mut fb, r, 0xff00_0000, 0xffff_ffff);
    px
}

#[test]
fn a_one_row_gradient_draws_nothing() {
    assert!(paint(Rect { x: 0, y: 0, w: 4, h: 1 }).iter().all(|&p| p == 0));
}

#[test]
fn a_scrolled_gradient_starts_at_its_colour_there() {
    let px = paint(Rect { x: 0, y: -5, w: 4, h: 11 });
    let red = (px[0] >> 16) & 0xff;
    assert!((124..=130).contains(&red), "half way down starts at {red}");
}
