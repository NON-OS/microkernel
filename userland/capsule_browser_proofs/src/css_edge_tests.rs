// NONOS Operating System (AGPL-3.0-or-later)
//! Edges of the stylesheet reader: an escape right after a hyphen starts
//! an identifier, and a block keeps at most its cap of declarations.

use crate::browser::css::parse::parse_decls;
use crate::probe::Page;

#[test]
fn an_escape_after_a_hyphen_starts_an_identifier() {
    let html =
        "<style>body{margin:0}.-\\41{width:50px}</style><div id=d class=-A style=height:1px></div>";
    assert_eq!(Page::at(html, (800, 600)).rect("d")[2], 50);
}

#[test]
fn a_block_keeps_its_cap_of_declarations() {
    let block = "a:b;".repeat(8193);
    assert_eq!(parse_decls(&block).len(), 8192);
    assert_eq!(parse_decls(&"a:b;".repeat(8192)).len(), 8192);
}
