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

//! A /readme.txt nobody vouched for, as the viewer takes it: up to its
//! byte budget and valid UTF-8, the content width chosen by the first two
//! bytes. The parse and the wrap never panic or run on; every word of a
//! block reaches a line, in order; and a line of more than one word is no
//! wider than its block's limit.

#![no_main]

use libfuzzer_sys::fuzz_target;
use mdview_layout_tests::layout::{indent, parse, wrap, Style};
use mdview_layout_tests::verdict::refuse_bytes;
use mdview_layout_tests::{line_width, measure, words};

fuzz_target!(|data: &[u8]| {
    let [a, b, rest @ ..] = data else { return };
    let width = i32::from(u16::from_le_bytes([*a, *b]) % 2048) - 16;
    if refuse_bytes(rest.len()).is_some() {
        return;
    }
    let Ok(text) = core::str::from_utf8(rest) else { return };
    let blocks = parse(text);
    let lines = wrap(&blocks, width, measure);
    let flowed: Vec<String> = blocks
        .iter()
        .filter(|b| b.style != Style::Code)
        .flat_map(|b| b.spans.iter().flat_map(|s| s.text.split_whitespace()))
        .map(String::from)
        .collect();
    let drawn: Vec<String> = lines
        .iter()
        .filter(|l| l.style != Style::Code)
        .flat_map(|l| l.spans.iter().flat_map(|s| s.text.split_whitespace()))
        .map(String::from)
        .collect();
    assert_eq!(flowed, drawn, "the wrap lost or moved a word");
    for line in lines.iter().filter(|l| l.style != Style::Code && words(l) > 1) {
        let limit = (width - indent(line.style)).max(1);
        // Each span rounds its own measure: one unit of slack a span.
        let slack = line.spans.len() as i32;
        assert!(
            line_width(line) <= limit + slack,
            "a line {} wide under {limit}",
            line_width(line)
        );
    }
});
