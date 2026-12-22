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
//! The reader's shape for any text: one block a line, the text given back
//! whole from the blocks, each block in its kind's style, and text that is
//! not UTF-8 read as one empty paragraph.

use crate::doc::block::Block;
use crate::doc::document::Doc;
use crate::doc::kind::BlockKind;
use crate::doc::style::RunStyle;
use crate::doc::text_bridge::doc_from_text;

/// The text `d` was read from: a heading's marks put back, a page break as
/// its form feed, one line a block.
fn written(d: &Doc) -> String {
    let line = |b: &Block| match b.kind {
        BlockKind::Heading(n) => format!("{} {}", "#".repeat(n as usize), b.as_str()),
        BlockKind::PageBreak => "\u{c}".into(),
        BlockKind::Paragraph => b.as_str().into(),
    };
    d.blocks.iter().map(line).collect::<Vec<_>>().join("\n")
}

#[test]
fn any_text_is_one_block_a_line_that_gives_the_text_back() {
    let pieces = ["#", "# ", "###### ", "####### ", "a", "\u{e9}", " ", "\n", "\u{c}", "\r"];
    let mut x: u64 = 0x2545_F491_4F6C_DD1D;
    for _ in 0..20_000 {
        let n = (x % 24) as usize;
        let src: String = (0..n)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                pieces[(x % pieces.len() as u64) as usize]
            })
            .collect();
        let d = doc_from_text(src.as_bytes());
        assert_eq!(d.blocks.len(), src.split('\n').count(), "{src:?}");
        assert_eq!(written(&d), src, "the blocks give {src:?} back");
        for b in &d.blocks {
            let want = match b.kind {
                BlockKind::Heading(n) => RunStyle::heading(n),
                _ => RunStyle::body(),
            };
            assert!(b.runs.iter().all(|r| r.style == want), "{:?} in its style", b.kind);
        }
    }
}

#[test]
fn text_that_is_not_utf8_reads_as_one_empty_paragraph() {
    for src in [&b"\xff"[..], b"# ok\n\xc3", b""] {
        let d = doc_from_text(src);
        let got: Vec<(BlockKind, &str)> = d.blocks.iter().map(|b| (b.kind, b.as_str())).collect();
        assert_eq!(got, [(BlockKind::Paragraph, "")], "{src:?}");
    }
}
