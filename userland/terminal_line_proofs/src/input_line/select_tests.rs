// NONOS Operating System (AGPL-3.0-or-later)
//! The pointer selection holds both its ends: the first and last cell are
//! in it whichever way it was dragged, a block takes its edge columns, a
//! selection of one cell holds that cell, and a search match shades its
//! first and last cells.

use nonos_vt::Pos;

use super::select::{in_span, Selection};

fn sel(a: (u64, usize), h: (u64, usize), block: bool) -> Selection {
    let pos = |(line, col)| Pos { line, col };
    Selection { anchor: pos(a), head: pos(h), block }
}

#[test]
fn both_ends_are_in_the_selection_whichever_way_it_was_dragged() {
    for s in [sel((1, 2), (3, 5), false), sel((3, 5), (1, 2), false)] {
        assert!(s.contains(1, 2) && s.contains(3, 5), "the first and last cells");
        assert!(!s.contains(1, 1) && !s.contains(3, 6), "and nothing past them");
        assert!(s.contains(2, 0) && s.contains(2, 999), "a middle line whole");
    }
}

#[test]
fn a_block_takes_its_edge_columns_and_one_cell_holds_itself() {
    let b = sel((1, 6), (3, 2), true);
    assert!(b.contains(2, 2) && b.contains(2, 6) && !b.contains(2, 7) && !b.contains(2, 1));
    let one = sel((4, 4), (4, 4), false);
    assert!(one.contains(4, 4) && !one.contains(4, 5) && !one.contains(4, 3));
    assert_eq!(one.ordered(), (Pos { line: 4, col: 4 }, Pos { line: 4, col: 4 }));
}

#[test]
fn a_match_shades_its_first_and_last_cells() {
    let span = Some((Pos { line: 2, col: 3 }, Pos { line: 2, col: 5 }));
    assert!(in_span(span, 2, 3) && in_span(span, 2, 5));
    assert!(!in_span(span, 2, 2) && !in_span(span, 2, 6) && !in_span(None, 2, 4));
}
