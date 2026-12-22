// NONOS Operating System (AGPL-3.0-or-later)
//! The Home screen from the keyboard: Down and Tab walk the rail's rows, "View
//! all" while it is live and the document rows the paint laid out, Up and
//! Shift+Tab walk back, the focus is drawn on the focused control alone, and
//! Enter names the focused control to act on.

use nonos_app_skeleton::{KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_TAB, KEY_UP, MOD_SHIFT};
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::paint::PaintBuffer;
use nonos_toolkit::widgets::{Card, Controls, Rect};

use super::doc_ref::{section_title, DocRef};
use super::focus::{focus_key, focused, FocusKey};
use super::metrics::nav_row;
use super::metrics_pane::{doc_row, list_card, view_all};
use super::pick::HomePick;
use super::screen::paint_screen;
use super::state::{set_focus_at, HomeState, NAV_LABELS};
use crate::editor::square_tests::lock;
use crate::editor::strip_tests::{changed, W};

const H: u32 = 720;
const DOCS: [&str; 3] = ["/notes.txt", "/docs/long-name.md", "/src/main.rs"];

fn paint(nav: usize) -> Vec<u32> {
    let list: Vec<DocRef> =
        DOCS.iter().map(|&p| DocRef { name: p[1..].into(), path: p.into() }).collect();
    let h = scale().px(H);
    let mut px = vec![0u32; (W * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: W, width: W, height: h };
    paint_screen(&mut fb, nav, &list, &mut Controls::acting_on_press());
    px
}

/// The walk as the screen draws it: the rail, "View all" off Home, the rows.
fn walk(nav: usize) -> Vec<(HomePick, Rect)> {
    let title = section_title(nav);
    let (card, shown) = list_card(W, scale().px(H), title, DOCS.len());
    let content = Card::new().title(title).content(card);
    let mut out: Vec<_> = (0..NAV_LABELS.len()).map(|i| (HomePick::Nav(i), nav_row(i))).collect();
    if nav != 0 {
        out.push((HomePick::ViewAll, view_all(card, title).1));
    }
    out.extend((0..shown).map(|i| (HomePick::Doc(i), doc_row(content, i))));
    out
}

fn round(n: usize, code: u32, flags: u16) -> Vec<HomePick> {
    set_focus_at(None);
    let seen = (0..=n).map(|_| (focus_key(code, flags), focused().unwrap()).1).collect();
    set_focus_at(None);
    seen
}

#[test]
fn down_and_tab_walk_every_control_and_up_walks_back() {
    let _g = lock();
    for nav in 0..NAV_LABELS.len() {
        HomeState::select(nav);
        paint(nav);
        let order: Vec<HomePick> = walk(nav).into_iter().map(|(p, _)| p).collect();
        assert_eq!(order.len(), NAV_LABELS.len() + (nav != 0) as usize + DOCS.len());
        let mut ahead = order.clone();
        ahead.push(order[0]);
        assert_eq!(round(order.len(), KEY_DOWN, 0), ahead, "Down on {nav}");
        assert_eq!(round(order.len(), KEY_TAB, 0), ahead, "Tab on {nav}");
        let mut back: Vec<HomePick> = order.iter().rev().copied().collect();
        back.push(back[0]);
        assert_eq!(round(order.len(), KEY_UP, 0), back, "Up on {nav}");
        assert_eq!(round(order.len(), KEY_TAB, MOD_SHIFT), back, "Shift+Tab on {nav}");
        assert_eq!((focus_key(KEY_ESC, 0), focus_key(0x41, 0)), (None, None), "other keys");
        assert_eq!(focus_key(KEY_ENTER, 0), None, "Enter with no focus");
        for (i, &pick) in order.iter().enumerate() {
            set_focus_at(Some(i));
            assert_eq!(focus_key(KEY_ENTER, 0), Some(FocusKey::Act(pick)), "Enter on {pick:?}");
        }
        set_focus_at(None);
    }
    HomeState::select(0);
}

#[test]
fn the_focus_is_drawn_on_the_focused_control_alone() {
    let _g = lock();
    for (q, nav) in [4, 5, 6, 8].into_iter().flat_map(|q| [(q, 0), (q, 1)]) {
        (set_scale(q), HomeState::select(nav), set_focus_at(None));
        let plain = paint(nav);
        for (i, (pick, at)) in walk(nav).into_iter().enumerate() {
            set_focus_at(Some(i));
            let diff = changed(&plain, &paint(nav));
            let inside = |&(x, y): &(i32, i32)| {
                (at.x as i32..(at.x + at.w) as i32).contains(&x)
                    && (at.y as i32..(at.y + at.h) as i32).contains(&y)
            };
            assert!(!diff.is_empty() && diff.iter().all(inside), "{pick:?} on {nav} at {q}");
        }
    }
    (set_focus_at(None), HomeState::select(0), set_scale(4));
}
