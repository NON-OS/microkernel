// NONOS Operating System (AGPL-3.0-or-later)
//! A track list's tokens: a [name] group ends at its bracket even with no
//! space after it, and repeat() and minmax() run to their closing paren.

use crate::probe::Page;

fn cols(template: &str, n: usize) -> alloc::vec::Vec<(i32, i32)> {
    let mut items = alloc::string::String::new();
    for i in 0..n {
        items.push_str(&alloc::format!("<div id=c{i}></div>"));
    }
    let html = alloc::format!(
        "<style>body{{margin:0}}.g{{display:grid;gap:0;grid-template-columns:{template}}}\
         .g>div{{height:10px}}</style><div class=g>{items}</div>"
    );
    let p = Page::at(&html, (800, 600));
    (0..n).map(|i| p.rect(&alloc::format!("c{i}"))).map(|[x, _, w, _]| (x, w)).collect()
}

#[test]
fn a_name_group_ends_at_its_bracket() {
    assert_eq!(cols("[a]100px [b]50px", 2), [(0, 100), (100, 50)]);
}

#[test]
fn a_function_runs_to_its_closing_paren() {
    assert_eq!(cols("repeat(2, 30px) 40px", 3), [(0, 30), (30, 30), (60, 40)]);
    assert_eq!(cols("minmax(20px, 20px) 40px", 2), [(0, 20), (20, 40)]);
}
