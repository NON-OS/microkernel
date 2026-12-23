// NONOS Operating System (AGPL-3.0-or-later)
//! Edges of the terminal chrome: the left rail at exactly its minimum
//! window width, the width the strip asks for, and a search bar narrower
//! than its field.

use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::size::TABS_H;
use nonos_toolkit::widgets::Rect;

use crate::find_view::view;
use crate::layout::limits::LEFT_RAIL_MIN_W;
use crate::layout::{compute, Chrome, Rails};
use crate::strip::nominal_w;
use crate::strip_boxes::serial;
use crate::tab_bar::mode_switch::switch_w;

#[test]
fn the_rail_shows_at_its_minimum_width() {
    let _g = serial();
    let c = Chrome {
        titlebar_h: 30,
        tabstrip_h: 28,
        body_pad_top: 4,
        footer_h: 20,
        text_left: 8,
        row_h: 16,
    };
    let w = scale().px(LEFT_RAIL_MIN_W);
    assert_eq!(compute(w, 480, &c, Rails { left: 200 }).left_rail.w, 200);
    assert_eq!(compute(w - 1, 480, &c, Rails { left: 200 }).left_rail.w, 0);
}

#[test]
fn the_strip_asks_room_for_the_tools_and_the_new_tab_button() {
    let _g = serial();
    assert_eq!(nominal_w(0), switch_w() + 4 * scale().px(TABS_H));
}

#[test]
fn a_narrow_search_bar_keeps_its_parts_inside_it() {
    let _g = serial();
    let input = Rect { x: 0, y: 0, w: 40, h: 28 };
    let footer = Rect { x: 0, y: 28, w: 40, h: 20 };
    let v = view(input, footer, true);
    assert!(v.field.x + v.field.w <= input.w, "field {:?}", (v.field.x, v.field.w));
    let mark = v.case.expect("the case mark");
    assert!(mark.x + mark.w <= input.w, "mark {:?}", (mark.x, mark.w));
}
