// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The block parser and inline spans, against small pages and against every
//! page under `docs/`.

use nonos_docs_core::{outline, parse, parse_inline, slug, Block, Inline};

fn text(s: &str) -> Inline {
    Inline::Text(s.into())
}

#[test]
fn headings_paragraphs_and_rules() {
    let b = parse("# Title\n\nOne\nline.\n\n---\n## Two ##\n");
    assert_eq!(b[0], Block::Heading { level: 1, text: vec![text("Title")] });
    assert_eq!(b[1], Block::Paragraph(vec![text("One line.")]));
    assert_eq!(b[2], Block::Rule);
    assert_eq!(b[3], Block::Heading { level: 2, text: vec![text("Two")] });
}

#[test]
fn fenced_code_keeps_its_lines() {
    let b = parse("```sh\nmake run\n  indented\n```\nafter\n");
    assert_eq!(b[0], Block::Code { lang: "sh".into(), text: "make run\n  indented\n".into() });
    assert_eq!(b[1], Block::Paragraph(vec![text("after")]));
}

#[test]
fn lists_nest_and_number() {
    let b = parse("3. first\n   more\n4. second\n   - inner\n");
    let Block::List { start, items } = &b[0] else { panic!("{b:?}") };
    assert_eq!(*start, Some(3));
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].text, vec![text("first more")]);
    assert!(matches!(items[1].children[0], Block::List { start: None, .. }));
}

#[test]
fn an_item_body_indented_by_a_wide_blank_is_read() {
    let b = parse("+ a\n\t- b\n\t\u{a0}- c\n");
    let Block::List { items, .. } = &b[0] else { panic!("{b:?}") };
    assert_eq!(items[0].text, vec![text("a")]);
    let Block::List { items, .. } = &items[0].children[0] else { panic!("{items:?}") };
    let said = format!("{items:?}");
    assert!(said.contains("\"b") && said.contains('c'), "{said}");
}

#[test]
fn tables_split_cells_but_not_code() {
    let b = parse("| A | B |\n|---|:-:|\n| `x|y` | z |\n");
    let Block::Table { head, rows } = &b[0] else { panic!("{b:?}") };
    assert_eq!(head.len(), 2);
    assert_eq!(rows[0][0], vec![Inline::Code("x|y".into())]);
}

#[test]
fn quotes_and_comments() {
    let b = parse("<!-- hidden\nstill -->\n> quoted\n> text\n");
    assert_eq!(b, vec![Block::Quote(vec![Block::Paragraph(vec![text("quoted text")])])]);
}

#[test]
fn inline_spans() {
    let s = parse_inline("a `b` **c** *d* [e](f.md#g) ![h](i.png) \\*j");
    assert_eq!(s[1], Inline::Code("b".into()));
    assert_eq!(s[3], Inline::Strong(vec![text("c")]));
    assert_eq!(s[5], Inline::Emph(vec![text("d")]));
    assert_eq!(s[7], Inline::Link { target: "f.md#g".into(), text: vec![text("e")] });
    assert_eq!(s[9], text("h"));
    assert_eq!(s[10], text(" *j"));
}

#[test]
fn unclosed_markers_stay_text() {
    assert_eq!(parse_inline("2 * 3 and snake_case_name"), vec![text("2 * 3 and snake_case_name")]);
}

#[test]
fn anchors_follow_the_host_rule() {
    assert_eq!(slug("The `nsh` shell: a first hour"), "the-nsh-shell-a-first-hour");
    assert_eq!(slug("Wi-Fi and networking"), "wi-fi-and-networking");
    let o = outline(&parse("# A\n## B\n## B\n## B 1\n"));
    let anchors: Vec<_> = o.iter().map(|h| h.anchor.as_str()).collect();
    assert_eq!(anchors, ["a", "b", "b-1", "b-1"]);
}

#[test]
fn every_page_parses_and_titles_itself() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs");
    let mut stack = vec![std::path::PathBuf::from(root)];
    let mut pages = 0;
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "md") {
                let src = std::fs::read_to_string(&p).unwrap();
                let blocks = parse(&src);
                assert!(src.trim().is_empty() || !blocks.is_empty(), "{}", p.display());
                for h in outline(&blocks) {
                    assert!(h.block < blocks.len());
                }
                pages += 1;
            }
        }
    }
    assert!(pages > 100, "{pages} pages");
}

/// A fenced block whose fence is set in by a no-break space, two bytes of
/// whitespace, keeps each code line whole after a set-in it shares, and
/// never cuts a line inside a character.
#[test]
fn a_code_line_set_in_by_a_wide_space_keeps_its_characters_whole() {
    let page = "\u{a0}```\n \u{a0}x\n\u{a0}y\n  z\n\u{a0}```\n";
    let blocks = parse(page);
    let Some(Block::Code { text, .. }) = blocks.first() else { panic!("{blocks:?}") };
    assert_eq!(text, "\u{a0}x\ny\nz\n");
}
