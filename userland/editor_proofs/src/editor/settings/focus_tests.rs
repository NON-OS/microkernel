// NONOS Operating System (AGPL-3.0-or-later)
//! The Settings screen from the keyboard: Down and Tab walk the rail's rows
//! then the section's, Up and Shift+Tab walk back, the focus is drawn on the
//! focused control alone, and Enter or Space acts on it as a press does.

use nonos_app_skeleton::{KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_TAB, KEY_UP, MOD_SHIFT};
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::widgets::{Controls, Rect};

use super::control_tests::{paint, row_at};
use super::focus::{focus_key, focused};
use super::geom::{nav_row, NAV_LABELS};
use super::pick::Pick;
use super::sect::section;
use super::state::{select_nav, set_focus_at};
use crate::editor::square_tests::lock;
use crate::editor::strip_tests::changed;

fn walk(nav: usize) -> Vec<(Pick, Rect)> {
    let rows = section(nav).map_or(0, |s| s.rows.len());
    let navs = (0..NAV_LABELS.len()).map(|i| (Pick::Nav(i), nav_row(i)));
    navs.chain((0..rows).map(|i| (Pick::Row(i), row_at(nav, i)))).collect()
}

fn round(nav: usize, code: u32, flags: u16) -> Vec<Pick> {
    set_focus_at(None);
    let n = walk(nav).len();
    let seen = (0..=n).map(|_| (focus_key(code, flags), focused().unwrap()).1).collect();
    set_focus_at(None);
    seen
}

#[test]
fn down_and_tab_walk_every_control_and_up_walks_back() {
    let _g = lock();
    for nav in 0..NAV_LABELS.len() {
        select_nav(nav);
        let order: Vec<Pick> = walk(nav).into_iter().map(|(p, _)| p).collect();
        let mut ahead = order.clone();
        ahead.push(order[0]);
        assert_eq!(round(nav, KEY_DOWN, 0), ahead, "Down in section {nav}");
        assert_eq!(round(nav, KEY_TAB, 0), ahead, "Tab in section {nav}");
        let mut back: Vec<Pick> = order.iter().rev().copied().collect();
        back.push(back[0]);
        assert_eq!(round(nav, KEY_UP, 0), back, "Up in section {nav}");
        assert_eq!(round(nav, KEY_TAB, MOD_SHIFT), back, "Shift+Tab in section {nav}");
        assert!(!focus_key(KEY_ESC, 0) && !focus_key(0x41, 0), "other keys pass");
        assert!(!focus_key(KEY_ENTER, 0) && focused().is_none(), "Enter with no focus");
    }
    select_nav(0);
}

#[test]
fn the_focus_is_drawn_on_the_focused_control_alone() {
    let _g = lock();
    for (q, nav) in [4, 5, 6, 8].into_iter().flat_map(|q| [(q, 0), (q, 1)]) {
        (set_scale(q), select_nav(nav), set_focus_at(None));
        let plain = paint(&mut Controls::acting_on_press());
        for (i, (pick, at)) in walk(nav).into_iter().enumerate() {
            set_focus_at(Some(i));
            let diff = changed(&plain, &paint(&mut Controls::acting_on_press()));
            let inside = |&(x, y): &(i32, i32)| {
                (at.x as i32..(at.x + at.w) as i32).contains(&x)
                    && (at.y as i32..(at.y + at.h) as i32).contains(&y)
            };
            assert!(!diff.is_empty() && diff.iter().all(inside), "{pick:?} at {q}");
        }
    }
    (set_focus_at(None), select_nav(0), set_scale(4));
}

#[test]
fn enter_and_space_act_as_a_press() {
    let _g = lock();
    select_nav(0);
    set_focus_at(Some(NAV_LABELS.len() - 1));
    assert!(focus_key(KEY_ENTER, 0));
    assert_eq!(super::state::state().nav, NAV_LABELS.len() - 1, "Enter selects the section");
    select_nav(0);
    set_focus_at(Some(NAV_LABELS.len()));
    let before = paint(&mut Controls::acting_on_press());
    assert!(focus_key(0x20, 0));
    assert_ne!(paint(&mut Controls::acting_on_press()), before, "Space flips the switch");
    assert!(focus_key(0x20, 0));
    assert_eq!(paint(&mut Controls::acting_on_press()), before, "and back");
    (set_focus_at(None), select_nav(0));
}
