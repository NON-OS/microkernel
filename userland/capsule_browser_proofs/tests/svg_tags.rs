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

//! The SVG walk pays for the bytes it reads from the image's work budget.
//! The tag budget is a band's, so a `use` fan-out through a group of long
//! attributes read the same bytes some hundred thousand times a band, for
//! nothing. Now such an image spends its work reading, and what comes
//! after is left unpainted, as anything past the budget is.

use capsule_browser_proofs::browser::image::decode::{decode_body, natural};

const HEAD: &str =
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"64\" height=\"64\" viewBox=\"0 0 64 64\">";
const RECT: &str = "<rect width=\"64\" height=\"64\" fill=\"#f00\"/></svg>";

/// A group with a 32 KB attribute, used ten thousand times through four
/// levels of groups of ten uses each, when `fan_out`; then a rect. The
/// uses stay well inside the tag budget and read 335 MB.
fn image(fan_out: bool) -> Vec<u8> {
    let mut svg = String::from(HEAD);
    svg.push_str("<defs><g id=\"p\" data-x=\"");
    svg.push_str(&"a".repeat(32 << 10));
    svg.push_str("\"></g>");
    for (level, below) in [("a", "p"), ("b", "a"), ("c", "b"), ("d", "c")] {
        svg.push_str(&format!("<g id=\"{level}\">"));
        for _ in 0..10 {
            svg.push_str(&format!("<use href=\"#{below}\"/>"));
        }
        svg.push_str("</g>");
    }
    svg.push_str("</defs>");
    if fan_out {
        svg.push_str("<use href=\"#d\"/>");
    }
    svg.push_str(RECT);
    svg.into_bytes()
}

fn painted(file: &[u8]) -> bool {
    let nat = natural(file).expect("an SVG of 64 by 64");
    let d = decode_body(file, nat).expect("the image decodes");
    d.px.iter().any(|&p| p >> 24 != 0)
}

#[test]
fn a_fan_out_of_long_tags_spends_the_work_it_reads() {
    assert!(!painted(&image(true)), "reading 335 MB of tags cost nothing");
}

#[test]
fn the_same_tags_read_once_still_paint() {
    assert!(painted(&image(false)), "the rect after the definitions drew nothing");
}
