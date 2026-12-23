// NONOS Operating System (AGPL-3.0-or-later)
//! A template area's implied lines may be named in full: name-start and
//! name-end place an item on the area's edges, on either side of a span.

use crate::probe::Page;

fn place(col: &str) -> (i32, i32) {
    let html = alloc::format!(
        "<style>body{{margin:0}}.g{{display:grid;gap:0;\
         grid-template-columns:100px 100px 100px;grid-template-areas:'a b b' 'c c d'}}\
         .g>div{{height:10px}}</style><div class=g><div id=i style='{col}'></div></div>"
    );
    let [x, _, w, _] = Page::at(&html, (800, 600)).rect("i");
    (x, w)
}

#[test]
fn full_area_line_names_place_on_its_edges() {
    assert_eq!(place("grid-column:b-start / b-end"), (100, 200));
    assert_eq!(place("grid-column:a-end / d-end"), (100, 200));
    assert_eq!(place("grid-column:a-start / b-start"), (0, 100));
}

#[test]
fn a_bracketed_name_comes_before_an_area_line() {
    let html = "<style>body{margin:0}.g{display:grid;gap:0;\
                grid-template-columns:[b-start] 100px 100px 100px;grid-template-areas:'a a b'}\
                .g>div{height:10px}</style><div class=g><div id=i style='grid-column:b-start / span 1'></div></div>";
    let [x, _, w, _] = Page::at(html, (800, 600)).rect("i");
    assert_eq!((x, w), (0, 100));
}
