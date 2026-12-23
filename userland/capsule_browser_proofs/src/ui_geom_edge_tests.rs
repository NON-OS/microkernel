// NONOS Operating System (AGPL-3.0-or-later)
//! Page geometry at its edges: four tab cards at exactly their least width,
//! cards and gaps filling the frame, a grid's height in whole rows, a row of
//! favourites that fills its columns, and the full sidebar at exactly the
//! width that earns it.

use crate::browser::ui::layout::{compute, SidebarMode};
use crate::browser::ui::limits::{sidebar_full, AUTO_FULL_MIN_W};
use crate::browser::ui::list_geom::ListGeom;
use crate::browser::ui::start_geom;

fn grid(w: i32) -> ListGeom {
    let mut g = ListGeom::new(1300, 800, 0);
    (g.frame.x, g.frame.w) = (0, w);
    g
}

#[test]
fn four_cards_fit_at_exactly_their_least_width() {
    assert_eq!(grid(4 * 200 + 3 * 20).cols(), 4);
    assert_eq!(grid(4 * 200 + 3 * 20 - 1).cols(), 3);
}

#[test]
fn the_cards_and_their_gaps_fill_the_frame() {
    let g = grid(860);
    let last = g.grid_rect(3, 4);
    assert_eq!((g.grid_rect(0, 4).w, last.right()), (200, 860));
}

#[test]
fn a_grid_is_as_tall_as_its_whole_rows() {
    let g = grid(860);
    assert_eq!(g.grid_h(2, 2), g.grid_h(1, 2), "two cards in two columns are one row");
    assert_eq!(g.grid_h(2, 2) - g.grid_h(0, 2), 196, "one row has no gap under it");
}

#[test]
fn favourites_that_fill_their_columns_take_whole_rows() {
    let cols = start_geom::compute(600, 800, 99, 0).cols;
    assert!(cols >= 2, "{cols} columns");
    let below = |favs: usize| {
        let g = start_geom::compute(600, 800, favs, 0);
        g.cards[0].y - g.tiles_y
    };
    let n = 2 * cols as usize;
    assert_eq!(below(n), below(n - 1), "two full rows are two rows, not three");
}

#[test]
fn the_full_sidebar_shows_at_exactly_its_width() {
    let w = AUTO_FULL_MIN_W as i32;
    assert_eq!(compute(w, 800, SidebarMode::Auto).sidebar.w, sidebar_full());
    assert_ne!(compute(w - 1, 800, SidebarMode::Auto).sidebar.w, sidebar_full());
}
