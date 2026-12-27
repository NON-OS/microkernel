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

//! The pack: build, read back, resolve links, search, and refuse damage.

use nonos_docs_core::pack::{build, Broken, Pack, PageIn};
use nonos_docs_core::{Block, Inline};

const INDEX: &str = "# Using\n\nOpen the [Terminal](terminal.md#keys), the [glossary](../overview/glossary.md#store),\n\
the [code](../../src/lib.rs) and [the site](https://nonos.systems). A [gone](missing.md) page.\n";
const TERMINAL: &str = "# Terminal\n\n## Keys\n\nThe terminal reads a line.\n\n## Pipes\n\nTerminal pipes join commands.\n";
const GLOSSARY: &str = "# Glossary\n\n<a id=\"store\"></a>**Store**: the kept home.\n";

fn pack() -> (Vec<u8>, Vec<nonos_docs_core::pack::Problem>) {
    let pages = [
        PageIn { path: "using/README.md", section: 0, src: INDEX },
        PageIn { path: "using/terminal.md", section: 0, src: TERMINAL },
    ];
    build(&["Using"], &pages, &[("overview/glossary.md", GLOSSARY)], &|p| p == "src/lib.rs")
}

fn links(blocks: &[Block]) -> Vec<String> {
    let Block::Paragraph(spans) = &blocks[1] else { panic!() };
    spans
        .iter()
        .filter_map(|s| match s {
            Inline::Link { target, .. } => Some(target.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn links_resolve_to_each_scheme() {
    let (bytes, problems) = pack();
    let p = Pack::open(&bytes).unwrap();
    assert_eq!(
        links(&p.blocks(0).unwrap()),
        [
            "doc:using/terminal.md#keys",
            "web:overview/glossary.md#store",
            "src:src/lib.rs",
            "https://nonos.systems",
            "broken:missing.md"
        ]
    );
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].why, Broken::NoTarget);
}

#[test]
fn tables_read_back() {
    let (bytes, _) = pack();
    let p = Pack::open(&bytes).unwrap();
    assert_eq!(p.sections[0].title, "Using");
    assert_eq!((p.sections[0].first, p.sections[0].count), (0, 2));
    assert_eq!(p.pages[1].title, "Terminal");
    assert_eq!(p.find("using/terminal.md"), Some(1));
    assert_eq!(p.blocks(1).unwrap(), nonos_docs_core::parse(TERMINAL));
}

#[test]
fn search_by_prefix_and_rank_by_title() {
    let (bytes, _) = pack();
    let p = Pack::open(&bytes).unwrap();
    let hits = p.search("term", 10);
    assert_eq!(hits.iter().map(|h| h.page).collect::<Vec<_>>(), [1, 0]);
    assert!(p.search("terminal pipes", 10).iter().all(|h| h.page == 1));
    assert_eq!(p.search("terminal pipes", 10)[0].heading, 3);
    assert_eq!(p.search("terminal", 10)[0].heading, 0);
    assert!(p.search("nothinglikethis", 10).is_empty());
    assert!(p.search("t", 10).is_empty());
}

#[test]
fn damage_reads_as_none_and_never_panics() {
    let (bytes, _) = pack();
    for cut in 0..bytes.len() {
        if let Some(p) = Pack::open(&bytes[..cut]) {
            for i in 0..p.pages.len() {
                let _ = p.blocks(i);
            }
        }
    }
    for at in 0..bytes.len() {
        let mut b = bytes.clone();
        b[at] ^= 0xff;
        if let Some(p) = Pack::open(&b) {
            let _ = p.search("terminal", 5);
            for i in 0..p.pages.len() {
                let _ = p.blocks(i);
            }
        }
    }
}

/// A citation of a line of a page opens the section that line is in.
#[test]
fn a_line_of_a_page_resolves_to_its_section() {
    let to = |anchor: &str| {
        let src = format!(
            "# From\n\nA [line](terminal.md#{anchor}) and [more](../overview/glossary.md#L3).\n"
        );
        let pages = [
            PageIn { path: "using/from.md", section: 0, src: &src },
            PageIn { path: "using/terminal.md", section: 0, src: TERMINAL },
        ];
        let (bytes, problems) =
            build(&["Using"], &pages, &[("overview/glossary.md", GLOSSARY)], &|_| false);
        let p = Pack::open(&bytes).unwrap();
        let found = links(&p.blocks(0).unwrap());
        assert_eq!(found[1], "web:overview/glossary.md#glossary");
        (found[0].clone(), problems.iter().map(|p| p.why).collect::<Vec<_>>())
    };
    for (anchor, section) in
        [("L1", "terminal"), ("L5", "keys"), ("L5-L9", "keys"), ("L9", "pipes")]
    {
        assert_eq!(to(anchor), (format!("doc:using/terminal.md#{section}"), vec![]), "{anchor}");
    }
    for anchor in ["L0", "L10", "L", "L5-", "L9-L5", "l5", "L5x"] {
        let broken = format!("broken:terminal.md#{anchor}");
        assert_eq!(to(anchor), (broken, vec![Broken::NoAnchor]), "{anchor}");
    }
}
