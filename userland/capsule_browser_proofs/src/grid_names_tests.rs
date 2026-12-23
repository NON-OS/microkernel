// NONOS Operating System (AGPL-3.0-or-later)
//! Named grid lines: a [name] in the column template is the line it opens,
//! and a template area gives its name-start and name-end lines and a
//! grid-area of its own name.

use crate::probe::Page;

const VP: (u32, u32) = (800, 600);

fn grid(style: &str, items: &str) -> Page {
    let html = alloc::format!(
        "<style>body{{margin:0}}.g{{display:grid;gap:0;{style}}}\
         .g>div{{height:10px}}</style><div class=g>{items}</div>"
    );
    Page::at(&html, VP)
}

#[test]
fn a_bracketed_name_is_the_line_it_opens() {
    let p = grid(
        "grid-template-columns:[a] 100px [mid] 100px [right] 100px",
        "<div id=i style='grid-column:mid / right'></div>",
    );
    let [x, _, w, _] = p.rect("i");
    assert_eq!((x, w), (100, 100));
}

const AREAS: &str = "grid-template-columns:100px 100px 100px;\
                     grid-template-areas:'a b b' 'c c d'";

#[test]
fn a_bare_area_name_starts_and_ends_on_its_edges() {
    let p = grid(AREAS, "<div id=i style='grid-column:b / b'></div>");
    let [x, _, w, _] = p.rect("i");
    assert_eq!((x, w), (100, 200));
}

#[test]
fn grid_area_takes_the_cells_of_its_name() {
    let p = grid(AREAS, "<div id=b style='grid-area:b'></div><div id=d style='grid-area:d'></div>");
    let [bx, by, bw, _] = p.rect("b");
    let [dx, dy, dw, _] = p.rect("d");
    assert_eq!((bx, by, bw), (100, 0, 200));
    assert_eq!((dx, dw), (200, 100));
    assert!(dy > by, "d is on the second row");
}
